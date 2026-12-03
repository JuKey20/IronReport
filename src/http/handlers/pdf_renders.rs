use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::reports::{RenderPdfParams, render_pdf};
use crate::config::iron_report::IronReport;
use crate::rules::TemplateId;
use crate::services::engine::EngineError;

#[laravel::input]
#[validate(anyone)]
pub struct StorePdfRender {
    #[validate(required, max_length(128), TemplateId)]
    pub template_id: String,
    pub document_metadata: Option<Value>,
    pub layout_options: Option<Value>,
    pub data: Value,
}

pub async fn store(config: Section<IronReport>, Valid(input): Valid<StorePdfRender>) -> Response {
    let params = RenderPdfParams {
        template_id: input.template_id,
        document_metadata: input.document_metadata,
        layout_options: input.layout_options,
        data: input.data,
    };

    match render_pdf(&config, params).await {
        Ok(output) => output
            .bytes
            .with_headers([
                ("content-type", "application/pdf"),
                ("cache-control", "no-store"),
                ("x-ironreport-pages", &output.page_count.to_string()),
                ("x-ironreport-duration-ms", &format!("{:.2}", output.duration_ms)),
            ])
            .into_response(),
        Err(EngineError::TemplateNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Requested template was not found." })),
        )
            .into_response(),
        Err(EngineError::InvalidTemplateId(id)) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Invalid template identifier.",
                "errors": { "template_id": [format!("Template '{id}' is not valid.")] }
            })),
        )
            .into_response(),
        Err(EngineError::CompilationFailed(detail)) => {
            tracing::warn!(error = %detail, "template compilation failed");
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "message": "Failed to compile report template." })),
            )
                .into_response()
        }
        Err(err) => {
            tracing::error!(error = %err, "unexpected pdf render error");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "message": "Failed to render PDF document." })),
            )
                .into_response()
        }
    }
}
