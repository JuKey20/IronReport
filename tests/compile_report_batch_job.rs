use app::actions::reports::{BatchItem, BatchNotification, BatchPayload, BatchStorageDestination};
use app::jobs::CompileReportBatch;
use app::models::ReportBatch;
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn compile_report_batch_job_renders_zips_uploads_and_delivers_webhook(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let http = client::fake().with(
        "core.app.internal/webhooks/reports/completed",
        json!({ "received": true }),
    );

    let batch = ReportBatch::factory().create().await?;

    let payload = BatchPayload {
        batch_id: batch.batch_id.clone(),
        organization_id: batch.organization_id.clone(),
        template_id: "invoice_standard".to_owned(),
        storage_destination: Some(BatchStorageDestination {
            kind: "s3".to_owned(),
            bucket: Some("enterprise-documents".to_owned()),
            prefix: "invoices/2026/12/".to_owned(),
        }),
        bundle_as_zip: true,
        zip_filename: Some("invoices_december_2026.zip".to_owned()),
        items: vec![
            BatchItem {
                file_name: "INV_202612_0001.pdf".to_owned(),
                data: json!({ "invoice_no": "INV-001", "client": "Acme Corp", "total": 50000000 }),
            },
            BatchItem {
                file_name: "INV_202612_0002.pdf".to_owned(),
                data: json!({ "invoice_no": "INV-002", "client": "Global Logistics", "total": 12500000 }),
            },
        ],
        notification: Some(BatchNotification {
            webhook_url: "https://core.app.internal/webhooks/reports/completed".to_owned(),
            auth_token: Some("whsec_live_99881122".to_owned()),
        }),
        pdf_standard: Some("pdf-a-2b".to_owned()),
    };

    app.job(CompileReportBatch { payload }).await.assert_succeeded();

    disk.assert_exists("invoices/2026/12/invoices_december_2026.zip").await;

    let updated = ReportBatch::find_or_fail(batch.id).await?;
    assert_eq!(updated.status, "completed");
    assert_eq!(updated.completed_items, 2);
    assert_eq!(
        updated.output_path.as_deref(),
        Some("invoices/2026/12/invoices_december_2026.zip")
    );

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn compile_report_batch_job_marks_batch_failed_when_template_missing(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("s3")?;
    let http = client::fake();

    let batch = ReportBatch::factory().create().await?;

    let payload = BatchPayload {
        batch_id: batch.batch_id.clone(),
        organization_id: batch.organization_id.clone(),
        template_id: "missing_batch_template".to_owned(),
        storage_destination: None,
        bundle_as_zip: false,
        zip_filename: None,
        items: vec![BatchItem {
            file_name: "DOC_001.pdf".to_owned(),
            data: json!({}),
        }],
        notification: Some(BatchNotification {
            webhook_url: "https://core.app.internal/webhooks/reports/failed".to_owned(),
            auth_token: None,
        }),
        pdf_standard: None,
    };

    app.job(CompileReportBatch { payload }).await.assert_failed();

    let updated = ReportBatch::find_or_fail(batch.id).await?;
    assert_eq!(updated.status, "failed");
    assert!(updated.error_message.is_some());
    http.assert_sent_count(1);

    Ok(())
}
