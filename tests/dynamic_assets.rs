use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use laravel::http::client;
use laravel::testing::prelude::*;

const TEST_API_TOKEN: &str = "ir_assets_test_token";
const SAMPLE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="24" viewBox="0 0 80 24"><rect width="80" height="24" fill="#0ea5e9"/><text x="8" y="16" font-size="12" fill="#ffffff">ACME</text></svg>"##;

fn configured_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .create()
}

#[laravel::test(app = configured_app)]
async fn renders_pdf_with_base64_dynamic_logo(app: Application) {
    let encoded = BASE64_STANDARD.encode(SAMPLE_SVG.as_bytes());
    let data_uri = format!("data:image/svg+xml;base64,{encoded}");

    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "invoice_standard",
            "assets": {
                "company_logo.svg": data_uri
            },
            "data": {
                "invoice_no": "INV_ASSET_01",
                "logo_path": "/dynamic/company_logo.svg",
                "client": "Acme Corp",
                "total": 15000000
            }
        }))
        .await;

    response.assert_ok().assert_header("content-type", "application/pdf");

    assert!(response.text().starts_with("%PDF-"));
}

#[laravel::test(app = configured_app)]
async fn renders_pdf_with_faked_remote_https_logo(app: Application) {
    let http = client::fake().with("cdn.example.com/logos/*", SAMPLE_SVG);

    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "invoice_standard",
            "assets": {
                "remote_logo.svg": "https://cdn.example.com/logos/acme.svg"
            },
            "data": {
                "invoice_no": "INV_ASSET_02",
                "logo_path": "/dynamic/remote_logo.svg",
                "client": "Global Logistics",
                "total": 12500000
            }
        }))
        .await;

    response.assert_ok().assert_header("content-type", "application/pdf");

    assert!(response.text().starts_with("%PDF-"));
    http.assert_sent_count(1);
}

#[laravel::test(app = configured_app)]
async fn blocks_ssrf_internal_and_metadata_urls(app: Application) {
    let http = client::fake();

    for blocked_url in [
        "http://127.0.0.1/secret.svg",
        "http://169.254.169.254/latest/meta-data/logo.svg",
        "http://localhost:8000/logo.svg",
        "http://10.0.0.5/internal.svg",
        "http://[::1]/loopback.svg",
        "https://metadata.google.internal/logo.svg",
    ] {
        let response = app
            .post("/api/v1/render/pdf")
            .token(TEST_API_TOKEN)
            .json(json!({
                "template_id": "invoice_standard",
                "assets": {
                    "logo.svg": blocked_url
                },
                "data": {
                    "client": "SSRF Test",
                    "total": 100
                }
            }))
            .await;

        response.assert_unprocessable();
    }

    http.assert_nothing_sent();
}

#[laravel::test(app = configured_app)]
async fn rejects_invalid_asset_filenames(app: Application) {
    let encoded = BASE64_STANDARD.encode(SAMPLE_SVG.as_bytes());

    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "invoice_standard",
            "assets": {
                "../evil.svg": encoded
            },
            "data": {
                "client": "Traversal Test",
                "total": 100
            }
        }))
        .await;

    response.assert_unprocessable();
}
