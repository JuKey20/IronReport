use app::console::consume_report_stream::enqueue_stream_message;
use app::jobs::CompileReportBatch;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn stream_message_persists_batch_and_dispatches_compile_job(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    let raw_message = json!({
        "batch_id": "batch_stream_01JEF9Z8XQMN",
        "organization_id": "org_enterprise_01",
        "template_id": "invoice_standard",
        "storage_destination": {
            "type": "s3",
            "bucket": "enterprise-documents",
            "prefix": "invoices/2026/12/"
        },
        "bundle_as_zip": true,
        "zip_filename": "invoices_december_2026.zip",
        "items": [
            {
                "file_name": "INV_202612_0001.pdf",
                "data": { "client": "Acme Corp", "total": 50000000 }
            }
        ],
        "notification": {
            "webhook_url": "https://core.app.internal/webhooks/reports/completed",
            "auth_token": "whsec_live_99881122"
        }
    })
    .to_string();

    let batch_id = enqueue_stream_message(&raw_message).await?;
    assert_eq!(batch_id, "batch_stream_01JEF9Z8XQMN");

    app.assert_database_has(
        "report_batches",
        json!({
            "batch_id": "batch_stream_01JEF9Z8XQMN",
            "status": "queued",
            "total_items": 1,
        }),
    )
    .await;

    queue.assert_pushed_where::<CompileReportBatch>(|job| job.payload.batch_id == "batch_stream_01JEF9Z8XQMN");

    Ok(())
}
