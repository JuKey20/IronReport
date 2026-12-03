use laravel::testing::prelude::*;

const TEST_API_TOKEN: &str = "ir_metrics_test_token";

fn configured_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .create()
}

#[laravel::test(app = configured_app)]
async fn healthz_returns_ok_status(app: Application) {
    app.get("/healthz")
        .await
        .assert_ok()
        .assert_json_path("status", "ok")
        .assert_json_path("service", "iron-report");
}

#[laravel::test(app = configured_app)]
async fn metrics_endpoint_exposes_ironreport_prometheus_series(app: Application) {
    app.post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "invoice_standard",
            "data": {
                "invoice_no": "INV-METRICS-1",
                "client": "Observability Corp",
                "total": 1000000
            }
        }))
        .await
        .assert_ok();

    let metrics_response = app.get("/metrics").await;
    metrics_response
        .assert_ok()
        .assert_header_contains("content-type", "text/plain");

    let body = metrics_response.text();
    assert!(body.contains("ironreport_render_duration_seconds"));
    assert!(body.contains("ironreport_pages_rendered_total"));
    assert!(body.contains("ironreport_active_compilations"));
}
