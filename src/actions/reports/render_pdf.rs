use serde_json::{Value, json};

use crate::config::iron_report::IronReport;
use crate::services::engine::{EngineError, PdfRenderer, RenderOutput, RenderRequest};

pub struct RenderPdfParams {
    pub template_id: String,
    pub document_metadata: Option<Value>,
    pub layout_options: Option<Value>,
    pub data: Value,
}

pub async fn render_pdf(config: &IronReport, params: RenderPdfParams) -> Result<RenderOutput, EngineError> {
    let renderer = PdfRenderer::from_config(config)?;
    let template_id = params.template_id;

    let payload = json!({
        "document_metadata": params.document_metadata.unwrap_or_else(|| json!({})),
        "layout_options": params.layout_options.unwrap_or_else(|| json!({})),
        "data": params.data,
    });

    let output = renderer
        .render(RenderRequest::new(template_id.clone(), payload))
        .await?;

    tracing::info!(
        template_id = %template_id,
        pages = output.page_count,
        duration_ms = output.duration_ms,
        bytes_out = output.bytes.len(),
        "pdf rendered",
    );

    Ok(output)
}
