use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::actions::reports::{BatchItem, BatchNotification, BatchPayload, BatchStorageDestination};
use crate::jobs::CompileReportBatch;
use crate::models::ReportBatch;
use crate::rules::{PdfStandardRule, TemplateId};

#[laravel::input]
#[validate(anyone)]
pub struct StoreReportBatch {
    #[validate(max_length(128))]
    pub batch_id: Option<String>,
    #[validate(required, max_length(128))]
    pub organization_id: String,
    #[validate(required, max_length(128), TemplateId)]
    pub template_id: String,
    pub storage_destination: Option<BatchStorageDestination>,
    pub bundle_as_zip: Option<bool>,
    #[validate(max_length(255))]
    pub zip_filename: Option<String>,
    #[validate(min_items(1))]
    pub items: Vec<BatchItem>,
    pub notification: Option<BatchNotification>,
    #[validate(PdfStandardRule)]
    pub pdf_standard: Option<String>,
}

pub async fn store(Valid(input): Valid<StoreReportBatch>) -> laravel::Result<Response> {
    let batch_id = input
        .batch_id
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_else(|| format!("batch_{}", Uuid::now_v7().simple()));
    let bundle_as_zip = input.bundle_as_zip.unwrap_or(false);
    let total_items = i32::try_from(input.items.len()).unwrap_or(i32::MAX);
    let storage_prefix = input.storage_destination.as_ref().map(|dest| dest.prefix.clone());

    let batch = create!(ReportBatch {
        batch_id: batch_id.clone(),
        organization_id: input.organization_id.clone(),
        template_id: input.template_id.clone(),
        status: "queued".to_owned(),
        total_items,
        completed_items: 0,
        bundle_as_zip,
        storage_prefix,
    })
    .await?;

    let payload = BatchPayload {
        batch_id: batch.batch_id.clone(),
        organization_id: input.organization_id,
        template_id: input.template_id,
        storage_destination: input.storage_destination,
        bundle_as_zip,
        zip_filename: input.zip_filename,
        items: input.items,
        notification: input.notification,
        pdf_standard: input.pdf_standard,
    };

    CompileReportBatch { payload }.dispatch().await?;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "batch_id": batch.batch_id,
            "status": batch.status,
            "total_items": batch.total_items,
            "completed_items": batch.completed_items,
        })),
    )
        .into_response())
}

pub async fn show(Params(batch_id): Params<String>) -> laravel::Result<Response> {
    let Some(batch) = ReportBatch::query()
        .filter(ReportBatch::batch_id.eq(&batch_id))
        .first()
        .await?
    else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Report batch was not found." })),
        )
            .into_response());
    };

    let percent = if batch.total_items > 0 {
        (f64::from(batch.completed_items) / f64::from(batch.total_items) * 100.0).round() as i32
    } else {
        0
    };

    Ok(Json(json!({
        "batch_id": batch.batch_id,
        "organization_id": batch.organization_id,
        "template_id": batch.template_id,
        "status": batch.status,
        "total_items": batch.total_items,
        "completed_items": batch.completed_items,
        "percent": percent,
        "bundle_as_zip": batch.bundle_as_zip,
        "output_path": batch.output_path,
        "error_message": batch.error_message,
    }))
    .into_response())
}
