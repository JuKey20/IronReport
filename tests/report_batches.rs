use app::jobs::CompileReportBatch;
use app::models::ReportBatch;
use laravel::queue;
use laravel::testing::prelude::*;

const TEST_API_TOKEN: &str = "ir_batches_test_token";

fn configured_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .create()
}

fn sample_batch_payload() -> serde_json::Value {
    json!({
        "batch_id": "batch_01JEF9Z8XQMN3821000000",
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
            },
            {
                "file_name": "INV_202612_0002.pdf",
                "data": { "client": "Global Logistics", "total": 12500000 }
            }
        ],
        "notification": {
            "webhook_url": "https://core.app.internal/webhooks/reports/completed",
            "auth_token": "whsec_live_99881122"
        }
    })
}

#[laravel::test(app = configured_app)]
async fn unauthenticated_batch_request_returns_401(app: Application) {
    app.post("/api/v1/render/batches")
        .json(sample_batch_payload())
        .await
        .assert_unauthorized();
}

#[laravel::test(app = configured_app)]
async fn empty_items_fails_validation_with_422(app: Application) {
    let response = app
        .post("/api/v1/render/batches")
        .token(TEST_API_TOKEN)
        .json(json!({
            "organization_id": "org_enterprise_01",
            "template_id": "invoice_standard",
            "items": []
        }))
        .await;

    response.assert_unprocessable();
    assert!(response.json()["errors"]["items"].is_array());
}

#[laravel::test(app = configured_app)]
async fn submitting_valid_batch_persists_record_and_dispatches_job(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();

    let response = app
        .post("/api/v1/render/batches")
        .token(TEST_API_TOKEN)
        .json(sample_batch_payload())
        .await;

    response
        .assert_status(202)
        .assert_json_path("batch_id", "batch_01JEF9Z8XQMN3821000000")
        .assert_json_path("status", "queued")
        .assert_json_path("total_items", 2);

    app.assert_database_has(
        "report_batches",
        json!({
            "batch_id": "batch_01JEF9Z8XQMN3821000000",
            "organization_id": "org_enterprise_01",
            "template_id": "invoice_standard",
            "status": "queued",
            "total_items": 2,
        }),
    )
    .await;

    queue.assert_pushed_where::<CompileReportBatch>(|job| {
        job.payload.batch_id == "batch_01JEF9Z8XQMN3821000000" && job.payload.items.len() == 2
    });

    Ok(())
}

#[laravel::test(app = configured_app)]
async fn show_returns_batch_status_or_404(app: Application) -> laravel::Result<()> {
    let batch = ReportBatch::factory()
        .completed("invoices/2026/12/invoices_december_2026.zip")
        .create()
        .await?;

    app.get(format!("/api/v1/render/batches/{}", batch.batch_id))
        .token(TEST_API_TOKEN)
        .await
        .assert_ok()
        .assert_json_path("batch_id", &batch.batch_id)
        .assert_json_path("status", "completed")
        .assert_json_path("percent", 100)
        .assert_json_path("output_path", "invoices/2026/12/invoices_december_2026.zip");

    app.get("/api/v1/render/batches/batch_does_not_exist")
        .token(TEST_API_TOKEN)
        .await
        .assert_not_found();

    Ok(())
}
