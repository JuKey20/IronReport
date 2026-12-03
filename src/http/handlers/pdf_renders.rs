use std::collections::HashMap;

use laravel::config::Section;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::reports::{RenderPdfParams, RenderReportError, render_pdf};
use crate::config::iron_report::IronReport;
use crate::rules::{PdfStandardRule, TemplateId};
use crate::services::assets::AssetError;
use crate::services::engine::{EngineError, PdfCompliance};

#[laravel::input]
#[validate(anyone)]
pub struct StorePdfRender {
    #[validate(required, max_length(128), TemplateId)]
    pub template_id: String,
    pub document_metadata: Option<Value>,
    pub layout_options: Option<Value>,
    pub data: Value,
    #[validate(PdfStandardRule)]
    pub pdf_standard: Option<String>,
    pub assets: Option<HashMap<String, String>>,
}

pub async fn store(config: Section<IronReport>, Valid(input): Valid<StorePdfRender>) -> Response {
    let pdf_compliance = input
        .pdf_standard
        .as_deref()
        .and_then(PdfCompliance::parse)
        .unwrap_or_default();

    let params = RenderPdfParams {
        template_id: input.template_id,
        document_metadata: input.document_metadata,
        layout_options: input.layout_options,
        data: input.data,
        pdf_compliance,
        assets: input.assets.unwrap_or_default(),
    };

    match render_pdf(&config, params).await {
        Ok(output) => output
            .bytes
            .with_headers([
                ("content-type", "application/pdf"),
                ("cache-control", "no-store"),
                ("x-ironreport-pages", &output.page_count.to_string()),
                ("x-ironreport-duration-ms", &format!("{:.2}", output.duration_ms)),
                ("x-ironreport-fingerprint", &output.fingerprint),
                ("x-ironreport-document-id", &output.document_id),
                ("x-ironreport-pdf-standard", output.pdf_compliance.as_str()),
            ])
            .into_response(),
        Err(RenderReportError::Engine(EngineError::TemplateNotFound(_))) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Requested template was not found." })),
        )
            .into_response(),
        Err(RenderReportError::Engine(EngineError::InvalidTemplateId(id))) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Invalid template identifier.",
                "errors": { "template_id": [format!("Template '{id}' is not valid.")] }
            })),
        )
            .into_response(),
        Err(RenderReportError::Engine(EngineError::CompilationFailed(detail))) => {
            tracing::warn!(error = %detail, "template compilation failed");
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "message": "Failed to compile report template." })),
            )
                .into_response()
        }
        Err(RenderReportError::Asset(AssetError::FetchFailed { name, reason })) => {
            tracing::warn!(asset = %name, error = %reason, "remote asset fetch failed");
            (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "message": format!("Failed to fetch remote asset '{name}'.") })),
            )
                .into_response()
        }
        Err(RenderReportError::Asset(err)) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": err.to_string(),
                "errors": { "assets": [err.to_string()] }
            })),
        )
            .into_response(),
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
