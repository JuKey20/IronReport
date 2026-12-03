use std::sync::Arc;

use laravel::model::update;
use laravel::redis;
use rayon::prelude::*;
use serde_json::json;
use tokio::sync::oneshot;

use crate::config::iron_report::IronReport;
use crate::models::ReportBatch;
use crate::services::archive::ArchiveEntry;
use crate::services::engine::{
    EngineError, PdfCompliance, PdfRenderer, RenderRequest, current_pdf_timestamp, current_typst_date,
};

use super::batch_types::BatchPayload;
use super::deliver_webhook::{BatchWebhookEvent, deliver_webhook};
use super::upload_artifacts::upload_artifacts;

#[derive(Debug, Clone)]
pub struct BatchOutcome {
    pub batch_id: String,
    pub output_path: String,
    pub uploaded_files: Vec<String>,
    pub total_items: usize,
}

pub async fn process_batch(config: &IronReport, payload: BatchPayload) -> laravel::Result<BatchOutcome> {
    let total_items = payload.items.len();
    let batch_id = payload.batch_id.clone();

    update_batch_status(&batch_id, "processing", 0, None, None).await?;
    report_redis_progress(&batch_id, 0, total_items, "processing").await;

    let compliance = payload
        .pdf_standard
        .as_deref()
        .and_then(PdfCompliance::parse)
        .unwrap_or_default();

    let render_result = compile_items_parallel(config, &payload, compliance).await;

    let entries = match render_result {
        Ok(entries) => entries,
        Err(err) => {
            let reason = err.to_string();
            mark_batch_failed(&payload, &reason).await?;
            return Err(laravel::Error::msg(reason));
        }
    };

    let prefix = payload
        .storage_destination
        .as_ref()
        .map(|dest| dest.prefix.as_str())
        .unwrap_or("");

    let uploaded = match upload_artifacts(
        &config.storage_disk,
        prefix,
        payload.bundle_as_zip,
        payload.zip_filename.as_deref(),
        &entries,
    )
    .await
    {
        Ok(uploaded) => uploaded,
        Err(err) => {
            let reason = err.to_string();
            mark_batch_failed(&payload, &reason).await?;
            return Err(laravel::Error::msg(reason));
        }
    };

    let completed = i32::try_from(total_items).unwrap_or(i32::MAX);
    update_batch_status(
        &batch_id,
        "completed",
        completed,
        Some(uploaded.primary_path.clone()),
        None,
    )
    .await?;
    report_redis_progress(&batch_id, total_items, total_items, "completed").await;

    if let Some(notification) = &payload.notification {
        let event = BatchWebhookEvent {
            batch_id: batch_id.clone(),
            organization_id: payload.organization_id.clone(),
            status: "completed".to_owned(),
            total_items,
            completed_items: total_items,
            output_path: Some(uploaded.primary_path.clone()),
            uploaded_files: uploaded.uploaded_files.clone(),
            error_message: None,
        };
        deliver_webhook(notification, &event).await?;
    }

    tracing::info!(
        batch_id = %batch_id,
        template_id = %payload.template_id,
        total_items,
        output_path = %uploaded.primary_path,
        "report batch compiled and uploaded",
    );

    Ok(BatchOutcome {
        batch_id,
        output_path: uploaded.primary_path,
        uploaded_files: uploaded.uploaded_files,
        total_items,
    })
}

async fn compile_items_parallel(
    config: &IronReport,
    payload: &BatchPayload,
    compliance: PdfCompliance,
) -> Result<Vec<ArchiveEntry>, EngineError> {
    let renderer = Arc::new(PdfRenderer::from_config(config)?);
    let template_id = payload.template_id.clone();
    let items = payload.items.clone();
    let today = current_typst_date();
    let timestamp = current_pdf_timestamp();

    let (tx, rx) = oneshot::channel();
    let pool_renderer = Arc::clone(&renderer);

    renderer.pool().spawn(move || {
        let results: Result<Vec<ArchiveEntry>, EngineError> = items
            .par_iter()
            .map(|item| {
                let doc_payload = json!({
                    "document_metadata": {},
                    "layout_options": {},
                    "data": item.data,
                });

                let request = RenderRequest::new(template_id.clone(), doc_payload)
                    .with_today(today)
                    .with_creation_timestamp(timestamp)
                    .with_pdf_compliance(compliance);

                let output = pool_renderer.render_sync(request)?;

                Ok(ArchiveEntry {
                    file_name: item.file_name.clone(),
                    bytes: output.bytes,
                })
            })
            .collect();

        let _ = tx.send(results);
    });

    rx.await.map_err(|_| EngineError::WorkerUnavailable)?
}

async fn mark_batch_failed(payload: &BatchPayload, reason: &str) -> laravel::Result<()> {
    let total_items = payload.items.len();

    update_batch_status(&payload.batch_id, "failed", 0, None, Some(reason.to_owned())).await?;
    report_redis_progress(&payload.batch_id, 0, total_items, "failed").await;

    if let Some(notification) = &payload.notification {
        let event = BatchWebhookEvent {
            batch_id: payload.batch_id.clone(),
            organization_id: payload.organization_id.clone(),
            status: "failed".to_owned(),
            total_items,
            completed_items: 0,
            output_path: None,
            uploaded_files: Vec::new(),
            error_message: Some(reason.to_owned()),
        };
        let _ = deliver_webhook(notification, &event).await;
    }

    Ok(())
}

async fn update_batch_status(
    batch_id: &str,
    status: &str,
    completed_items: i32,
    output_path: Option<String>,
    error_message: Option<String>,
) -> laravel::Result<()> {
    let Some(mut batch) = ReportBatch::query()
        .filter(ReportBatch::batch_id.eq(batch_id))
        .first()
        .await?
    else {
        return Ok(());
    };

    update!(batch {
        status: status.to_owned(),
        completed_items,
        output_path,
        error_message,
    })
    .await?;

    Ok(())
}

async fn report_redis_progress(batch_id: &str, current: usize, total: usize, status: &str) {
    let percent = if total > 0 {
        ((current as f64 / total as f64) * 100.0).round() as usize
    } else {
        0
    };
    let key = format!("report:progress:{batch_id}");

    let pairs = [
        ("current", current.to_string()),
        ("total", total.to_string()),
        ("percent", percent.to_string()),
        ("status", status.to_owned()),
    ];

    for (field, value) in pairs {
        if let Err(err) = redis::hset(&key, field, value).await {
            tracing::warn!(batch_id = %batch_id, error = %err, "failed to update redis progress hash");
            return;
        }
    }
}
