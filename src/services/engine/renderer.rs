use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use rayon::{ThreadPool, ThreadPoolBuilder};
use tokio::sync::oneshot;
use typst::foundations::Datetime;
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

use crate::config::iron_report::IronReport;

use super::error::EngineError;
use super::font_cache::FontCache;
use super::template_store::TemplateStore;
use super::world::IronReportWorld;

static GLOBAL_RENDER_POOL: OnceLock<Arc<ThreadPool>> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct RenderRequest {
    pub template_id: String,
    pub payload: serde_json::Value,
    pub virtual_files: HashMap<String, Vec<u8>>,
    pub today: Option<Datetime>,
}

impl RenderRequest {
    pub fn new(template_id: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            template_id: template_id.into(),
            payload,
            virtual_files: HashMap::new(),
            today: None,
        }
    }

    pub fn with_today(mut self, today: Datetime) -> Self {
        self.today = Some(today);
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

    pub async fn render(&self, mut request: RenderRequest) -> Result<RenderOutput, EngineError> {
        if request.today.is_none() {
            request.today = Some(current_typst_date());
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
        let started = Instant::now();
        let today = request.today.unwrap_or_else(current_typst_date);
        let payload_json =
            serde_json::to_vec(&request.payload).map_err(|err| EngineError::CompilationFailed(err.to_string()))?;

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
        let bytes = typst_pdf::pdf(&document, &PdfOptions::default()).map_err(|diagnostics| {
            let summary = diagnostics
                .iter()
                .map(|diag| diag.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");

            EngineError::PdfExportFailed(summary)
        })?;

        let duration_ms = started.elapsed().as_secs_f64() * 1000.0;

        Ok(RenderOutput {
            bytes,
            page_count,
            duration_ms,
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
