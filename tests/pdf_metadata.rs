use laravel::testing::prelude::*;

const TEST_API_TOKEN: &str = "ir_meta_test_token";

fn configured_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .create()
}

fn invoice_payload(pdf_standard: Option<&str>) -> serde_json::Value {
    let mut body = json!({
        "template_id": "invoice_standard",
        "document_metadata": {
            "title": "Archival Tax Invoice",
            "author": "IronReport Finance"
        },
        "data": {
            "invoice_no": "INV_202612_0100",
            "client": "PT Nusantara Arsip",
            "total": 25000000
        }
    });

    if let Some(standard) = pdf_standard {
        body["pdf_standard"] = json!(standard);
    }

    body
}

#[laravel::test(app = configured_app)]
async fn renders_pdf_a_2b_with_metadata_and_fingerprint(app: Application) {
    app.freeze_time();

    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(invoice_payload(Some("pdf-a-2b")))
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("x-ironreport-pdf-standard", "pdf-a-2b")
        .assert_header_present("x-ironreport-fingerprint")
        .assert_header_present("x-ironreport-document-id");

    let fingerprint = response.header("x-ironreport-fingerprint").unwrap();
    assert_eq!(fingerprint.len(), 64);

    let document_id = response.header("x-ironreport-document-id").unwrap();
    assert_eq!(document_id.len(), 36);

    let text = response.text();
    assert!(text.starts_with("%PDF-"));
    assert!(text.contains("pdfaid:part"));
}

#[laravel::test(app = configured_app)]
async fn renders_pdf_a_3b_archival_document(app: Application) {
    app.freeze_time();

    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(invoice_payload(Some("pdf-a-3b")))
        .await;

    response
        .assert_ok()
        .assert_header("x-ironreport-pdf-standard", "pdf-a-3b");

    let text = response.text();
    assert!(text.starts_with("%PDF-"));
    assert!(text.contains("pdfaid:part"));
}

#[laravel::test(app = configured_app)]
async fn frozen_time_produces_identical_sha256_fingerprint(app: Application) {
    app.freeze_time();

    let first = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(invoice_payload(Some("pdf-a-2b")))
        .await;

    let second = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(invoice_payload(Some("pdf-a-2b")))
        .await;

    first.assert_ok();
    second.assert_ok();

    assert_eq!(
        first.header("x-ironreport-fingerprint"),
        second.header("x-ironreport-fingerprint"),
    );
}

#[laravel::test(app = configured_app)]
async fn invalid_pdf_standard_returns_422(app: Application) {
    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(invoice_payload(Some("pdf-x-99")))
        .await;

    response.assert_unprocessable();
    assert!(response.json()["errors"]["pdf_standard"].is_array());
}
