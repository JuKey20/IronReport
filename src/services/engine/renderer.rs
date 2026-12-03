use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use rayon::{ThreadPool, ThreadPoolBuilder};
use sha2::{Digest, Sha256};
use tokio::sync::oneshot;
use typst::foundations::{Datetime, Smart};
use typst_layout::PagedDocument;
use typst_pdf::{PdfOptions, PdfStandard, PdfStandards, Timestamp};
use uuid::Uuid;

use crate::config::iron_report::IronReport;
use crate::services::metrics::{ActiveCompilationGuard, record_render};

use super::error::EngineError;
use super::font_cache::FontCache;
use super::template_store::TemplateStore;
use super::world::IronReportWorld;

static GLOBAL_RENDER_POOL: OnceLock<Arc<ThreadPool>> = OnceLock::new();

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PdfCompliance {
    #[default]
    Standard,
    PdfA2b,
    PdfA3b,
}

impl PdfCompliance {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "standard" => Some(Self::Standard),
            "pdf-a-2b" | "a-2b" => Some(Self::PdfA2b),
            "pdf-a-3b" | "a-3b" => Some(Self::PdfA3b),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::PdfA2b => "pdf-a-2b",
            Self::PdfA3b => "pdf-a-3b",
        }
    }

    fn to_pdf_standards(self) -> Result<PdfStandards, EngineError> {
        let list: &[PdfStandard] = match self {
            Self::Standard => &[],
            Self::PdfA2b => &[PdfStandard::A_2b],
            Self::PdfA3b => &[PdfStandard::A_3b],
        };

        PdfStandards::new(list).map_err(|err| EngineError::PdfExportFailed(err.message().to_string()))
    }
}

#[derive(Debug, Clone)]
pub struct RenderRequest {
    pub template_id: String,
    pub payload: serde_json::Value,
    pub virtual_files: HashMap<String, Vec<u8>>,
    pub today: Option<Datetime>,
    pub creation_timestamp: Option<Timestamp>,
    pub pdf_compliance: PdfCompliance,
}

impl RenderRequest {
    pub fn new(template_id: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            template_id: template_id.into(),
            payload,
            virtual_files: HashMap::new(),
            today: None,
            creation_timestamp: None,
            pdf_compliance: PdfCompliance::Standard,
        }
    }

    pub fn with_today(mut self, today: Datetime) -> Self {
        self.today = Some(today);
        self
    }

    pub fn with_creation_timestamp(mut self, timestamp: Timestamp) -> Self {
        self.creation_timestamp = Some(timestamp);
        self
    }

    pub fn with_pdf_compliance(mut self, compliance: PdfCompliance) -> Self {
        self.pdf_compliance = compliance;
        self
    }

    pub fn with_virtual_file(mut self, path: impl Into<String>, bytes: Vec<u8>) -> Self {
        self.virtual_files.insert(path.into(), bytes);
        self
    }
}

#[derive(Debug, Clone)]
pub struct RenderOutput {
    pub bytes: Vec<u8>,
    pub page_count: usize,
    pub duration_ms: f64,
    pub fingerprint: String,
    pub document_id: String,
    pub pdf_compliance: PdfCompliance,
}

#[derive(Clone)]
pub struct PdfRenderer {
    fonts: Arc<FontCache>,
    templates: Arc<TemplateStore>,
    pool: Arc<ThreadPool>,
}

impl PdfRenderer {
    pub fn from_config(config: &IronReport) -> Result<Self, EngineError> {
        let fonts = FontCache::global(&config.fonts_path());
        let templates = Arc::new(TemplateStore::new(config.templates_path(), config.branding_path()));
        let pool = global_render_pool(config.worker_threads());

        Ok(Self { fonts, templates, pool })
    }

    pub fn new(fonts: Arc<FontCache>, templates: Arc<TemplateStore>, threads: usize) -> Self {
        let pool = build_render_pool(threads.max(1));

        Self {
            fonts,
            templates,
            pool: Arc::new(pool),
        }
    }

    pub fn pool(&self) -> &ThreadPool {
        &self.pool
    }

    pub async fn render(&self, mut request: RenderRequest) -> Result<RenderOutput, EngineError> {
        if request.today.is_none() {
            request.today = Some(current_typst_date());
        }
        if request.creation_timestamp.is_none() {
            request.creation_timestamp = Some(current_pdf_timestamp());
        }

        let renderer = self.clone();
        let (tx, rx) = oneshot::channel();

        self.pool.spawn(move || {
            let result = renderer.render_sync(request);
            let _ = tx.send(result);
        });

        rx.await.map_err(|_| EngineError::WorkerUnavailable)?
    }

    pub fn render_sync(&self, request: RenderRequest) -> Result<RenderOutput, EngineError> {
        let _active_guard = ActiveCompilationGuard::enter();
        let started = Instant::now();
        let today = request.today.unwrap_or_else(current_typst_date);
        let timestamp = request.creation_timestamp.unwrap_or_else(current_pdf_timestamp);
        let payload_json =
            serde_json::to_vec(&request.payload).map_err(|err| EngineError::CompilationFailed(err.to_string()))?;

        let input_ident = format!("ironreport:{}:{}", request.template_id, sha256_hex(&payload_json),);

        let world = IronReportWorld::new(
            &request.template_id,
            payload_json,
            request.virtual_files,
            Arc::clone(&self.fonts),
            Arc::clone(&self.templates),
            today,
        )?;

        let warned = typst::compile::<PagedDocument>(&world);
        let document = warned.output.map_err(|diagnostics| {
            let summary = diagnostics
                .iter()
                .map(|diag| diag.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");

            EngineError::CompilationFailed(summary)
        })?;

        let page_count = document.pages().len();
        let standards = request.pdf_compliance.to_pdf_standards()?;
        let options = PdfOptions {
            ident: Smart::Custom(input_ident),
            creator: Smart::Custom(Some("IronReport Engine".to_owned())),
            timestamp: Some(timestamp),
            standards,
            ..PdfOptions::default()
        };

        let bytes = typst_pdf::pdf(&document, &options).map_err(|diagnostics| {
            let summary = diagnostics
                .iter()
                .map(|diag| diag.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");

            EngineError::PdfExportFailed(summary)
        })?;

        let fingerprint = sha256_hex(&bytes);
        let document_id = Uuid::now_v7().to_string();
        let elapsed_secs = started.elapsed().as_secs_f64();
        let duration_ms = elapsed_secs * 1000.0;

        record_render(&request.template_id, page_count, elapsed_secs);

        Ok(RenderOutput {
            bytes,
            page_count,
            duration_ms,
            fingerprint,
            document_id,
            pdf_compliance: request.pdf_compliance,
        })
    }
}

pub fn current_typst_date() -> Datetime {
    let now = laravel::now().date();

    Datetime::from_ymd(
        i32::from(now.year()),
        u8::try_from(now.month()).unwrap_or(1),
        u8::try_from(now.day()).unwrap_or(1),
    )
    .expect("valid calendar date")
}

pub fn current_pdf_timestamp() -> Timestamp {
    let now = laravel::now();
    let date = now.date();
    let time = now.time();

    let dt = Datetime::from_ymd_hms(
        i32::from(date.year()),
        u8::try_from(date.month()).unwrap_or(1),
        u8::try_from(date.day()).unwrap_or(1),
        u8::try_from(time.hour()).unwrap_or(0),
        u8::try_from(time.minute()).unwrap_or(0),
        u8::try_from(time.second()).unwrap_or(0),
    )
    .expect("valid calendar datetime");

    Timestamp::new_utc(dt)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

fn global_render_pool(threads: usize) -> Arc<ThreadPool> {
    Arc::clone(GLOBAL_RENDER_POOL.get_or_init(|| Arc::new(build_render_pool(threads.max(1)))))
}

fn build_render_pool(threads: usize) -> ThreadPool {
    ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|idx| format!("ironreport-render-{idx}"))
        .build()
        .expect("failed to build ironreport rayon thread pool")
}
