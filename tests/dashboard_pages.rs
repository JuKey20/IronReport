use app::models::ReportBatch;
use laravel::testing::prelude::*;

#[laravel::test]
async fn dashboard_renders_overview_stats_and_templates(app: Application) -> laravel::Result<()> {
    let _batch = ReportBatch::factory()
        .completed("invoices/2026/12/out.zip")
        .create()
        .await?;

    app.get("/dashboard")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard/Index")
        .has("stats")
        .has("engine")
        .has("templates")
        .has("recentBatches");

    Ok(())
}

#[laravel::test]
async fn playground_renders_page_and_compiles_preview_pdf(app: Application) {
    app.get("/playground")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Playground/Index")
        .has("templates")
        .has("presets");

    let response = app
        .post("/playground/render")
        .json(json!({
            "template_id": "invoice_standard",
            "pdf_standard": "pdf-a-2b",
            "data": {
                "invoice_no": "INV-PLAY-01",
                "client": "Playground Corp",
                "total": 9900000
            }
        }))
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("x-ironreport-pdf-standard", "pdf-a-2b");

    assert!(response.text().starts_with("%PDF-"));
}

#[laravel::test]
async fn batches_page_lists_report_batches(app: Application) -> laravel::Result<()> {
    let _batch = ReportBatch::factory().create().await?;

    app.get("/batches")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Batches/Index")
        .has("batches");

    Ok(())
}
