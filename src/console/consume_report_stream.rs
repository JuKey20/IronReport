use std::collections::HashMap;

use laravel::console::{Console, command};
use laravel::model::create;
use laravel::redis;

use crate::actions::reports::BatchPayload;
use crate::config::iron_report::IronReport;
use crate::jobs::CompileReportBatch;
use crate::models::ReportBatch;
use crate::services::engine::TemplateStore;

type StreamMessageFields = HashMap<String, String>;
type StreamEntry = (String, StreamMessageFields);
type StreamReadReply = Vec<(String, Vec<StreamEntry>)>;

pub fn parse_stream_payload(raw_json: &str) -> Result<BatchPayload, serde_json::Error> {
    serde_json::from_str(raw_json)
}

pub async fn enqueue_stream_message(raw_json: &str) -> laravel::Result<String> {
    let payload = parse_stream_payload(raw_json)
        .map_err(|err| laravel::Error::msg(format!("invalid stream batch payload: {err}")))?;

    TemplateStore::validate_template_id(&payload.template_id).map_err(|err| laravel::Error::msg(err.to_string()))?;

    if payload.items.is_empty() {
        return Err(laravel::Error::msg("batch payload must contain at least one item"));
    }

    let existing = ReportBatch::query()
        .filter(ReportBatch::batch_id.eq(&payload.batch_id))
        .first()
        .await?;

    if existing.is_none() {
        let total_items = i32::try_from(payload.items.len()).unwrap_or(i32::MAX);
        let storage_prefix = payload.storage_destination.as_ref().map(|dest| dest.prefix.clone());

        create!(ReportBatch {
            batch_id: payload.batch_id.clone(),
            organization_id: payload.organization_id.clone(),
            template_id: payload.template_id.clone(),
            status: "queued".to_owned(),
            total_items,
            completed_items: 0,
            bundle_as_zip: payload.bundle_as_zip,
            storage_prefix,
        })
        .await?;
    }

    let batch_id = payload.batch_id.clone();
    CompileReportBatch { payload }.dispatch().await?;

    Ok(batch_id)
}

/// Consume bulk report jobs from the configured Redis Stream (`report:jobs`).
#[command("ironreport:consume-stream")]
async fn consume_report_stream(console: &mut Console) -> laravel::Result<()> {
    let config = laravel::config().section::<IronReport>().clone();
    let stream = config.redis_stream;
    let group = config.redis_group;
    let consumer = format!("worker-{}", std::process::id());

    let conn = redis::default_connection()?;

    let create_group: Result<String, _> = conn
        .command("XGROUP")
        .arg("CREATE")
        .arg(&stream)
        .arg(&group)
        .arg("$")
        .arg("MKSTREAM")
        .await;

    if let Err(err) = create_group
        && !err.to_string().contains("BUSYGROUP")
    {
        return Err(laravel::Error::msg(format!(
            "failed to initialize redis consumer group: {err}"
        )));
    }

    console.line(format!(
        "Listening on Redis stream '{stream}' (group: '{group}', consumer: '{consumer}')..."
    ));

    loop {
        let entries: StreamReadReply = conn
            .command("XREADGROUP")
            .arg("GROUP")
            .arg(&group)
            .arg(&consumer)
            .arg("COUNT")
            .arg(10)
            .arg("BLOCK")
            .arg(2000)
            .arg("STREAMS")
            .arg(&stream)
            .arg(">")
            .await
            .unwrap_or_default();

        for (_, messages) in entries {
            for (entry_id, fields) in messages {
                let raw_payload = fields.get("payload").or_else(|| fields.get("data")).map(String::as_str);

                let Some(json_body) = raw_payload else {
                    tracing::warn!(entry_id = %entry_id, "skipping stream entry without payload field");
                    let _: Result<i64, _> = conn.command("XACK").arg(&stream).arg(&group).arg(&entry_id).await;
                    continue;
                };

                match enqueue_stream_message(json_body).await {
                    Ok(batch_id) => {
                        tracing::info!(entry_id = %entry_id, batch_id = %batch_id, "dispatched batch from redis stream");
                        let _: Result<i64, _> = conn.command("XACK").arg(&stream).arg(&group).arg(&entry_id).await;
                    }
                    Err(err) => {
                        tracing::error!(entry_id = %entry_id, error = %err, "failed to enqueue stream batch");
                    }
                }
            }
        }
    }
}
