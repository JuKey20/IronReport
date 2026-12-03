use std::collections::HashMap;

use serde_json::{Value, json};

use crate::config::iron_report::IronReport;
use crate::services::assets::{AssetError, resolve_assets};
use crate::services::engine::{EngineError, PdfCompliance, PdfRenderer, RenderOutput, RenderRequest};

#[derive(Debug, thiserror::Error)]
pub enum RenderReportError {
    #[error(transparent)]
    Engine(#[from] EngineError),

    #[error(transparent)]
    Asset(#[from] AssetError),
}

pub struct RenderPdfParams {
    pub template_id: String,
    pub document_metadata: Option<Value>,
    pub layout_options: Option<Value>,
    pub data: Value,
    pub pdf_compliance: PdfCompliance,
    pub assets: HashMap<String, String>,
}

pub async fn render_pdf(config: &IronReport, params: RenderPdfParams) -> Result<RenderOutput, RenderReportError> {
    let renderer = PdfRenderer::from_config(config)?;
    let template_id = params.template_id;
    let resolved_assets = resolve_assets(&params.assets).await?;

    let payload = json!({
        "document_metadata": params.document_metadata.unwrap_or_else(|| json!({})),
        "layout_options": params.layout_options.unwrap_or_else(|| json!({})),
        "data": params.data,
    });

    let mut request = RenderRequest::new(template_id.clone(), payload).with_pdf_compliance(params.pdf_compliance);

    for (path, bytes) in resolved_assets {
        request = request.with_virtual_file(path, bytes);
    }

    let output = renderer.render(request).await?;

    tracing::info!(
        template_id = %template_id,
        pages = output.page_count,
        duration_ms = output.duration_ms,
        bytes_out = output.bytes.len(),
        pdf_standard = output.pdf_compliance.as_str(),
        fingerprint = %output.fingerprint,
        document_id = %output.document_id,
        "pdf rendered",
    );

    Ok(output)
}
