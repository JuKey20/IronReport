use laravel::testing::prelude::*;

const TEST_API_TOKEN: &str = "ir_test_secret_token_9988";

fn configured_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .create()
}

fn small_limit_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .with_env("IRONREPORT_MAX_PAYLOAD_BYTES", "128")
        .create()
}

fn sample_lha_payload() -> serde_json::Value {
    json!({
        "template_id": "audit_lha_summary",
        "document_metadata": {
            "title": "Laporan Hasil Audit - PT Maju Bersama",
            "author": "Inspektorat Internal",
            "confidential": true
        },
        "layout_options": {
            "paper_size": "a4",
            "orientation": "portrait",
            "margin": {
                "top": "2.5cm",
                "bottom": "2.5cm",
                "left": "3cm",
                "right": "2.5cm"
            }
        },
        "data": {
            "nomor_lha": "LHA/2026/XI/0042",
            "tanggal_terbit": "2026-12-03",
            "tim_audit": {
                "katim": "Adjie Bintang",
                "anggota": ["Rian Pratama", "Siti Nurhaliza"]
            },
            "ringkasan_eksekutif": "Pemeriksaan atas kepatuhan operasional...",
            "daftar_temuan": [
                {
                    "kode": "T-01",
                    "judul": "Keterlambatan Rekonsiliasi Inventaris Gudang",
                    "bobot": "TINGGI",
                    "nominal": 14500000.00,
                    "rekomendasi": "Segera terapkan sistem automated streaming ingestion."
                },
                {
                    "kode": "T-02",
                    "judul": "Ketidaksesuaian Bukti Pengeluaran Kas Kecil",
                    "bobot": "SEDANG",
                    "nominal": 2350000.00,
                    "rekomendasi": "Revisi SOP approval form di tingkat supervisor."
                }
            ]
        }
    })
}

#[laravel::test(app = configured_app)]
async fn unauthenticated_requests_are_rejected_with_401(app: Application) {
    app.post("/api/v1/render/pdf")
        .json(sample_lha_payload())
        .await
        .assert_unauthorized();
}

#[laravel::test(app = configured_app)]
async fn invalid_bearer_token_is_rejected_with_401(app: Application) {
    app.post("/api/v1/render/pdf")
        .token("wrong_token")
        .json(sample_lha_payload())
        .await
        .assert_unauthorized();
}

#[laravel::test(app = configured_app)]
async fn invalid_template_id_fails_validation_with_422(app: Application) {
    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "../etc/passwd",
            "data": {}
        }))
        .await;

    response.assert_unprocessable();
    assert!(response.json()["errors"]["template_id"].is_array());
}

#[laravel::test(app = configured_app)]
async fn missing_template_returns_404(app: Application) {
    app.post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "nonexistent_report",
            "data": {}
        }))
        .await
        .assert_not_found();
}

#[laravel::test(app = small_limit_app)]
async fn oversized_payload_returns_413(app: Application) {
    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(sample_lha_payload())
        .await;

    response.assert_status(413);
}

#[laravel::test(app = configured_app)]
async fn valid_request_with_bearer_token_renders_pdf(app: Application) {
    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(sample_lha_payload())
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("x-ironreport-pages", "1");

    assert!(response.text().starts_with("%PDF-"));
}

#[laravel::test(app = configured_app)]
async fn valid_request_with_x_api_key_renders_pdf(app: Application) {
    let response = app
        .post("/api/v1/render/pdf")
        .header("x-api-key", TEST_API_TOKEN)
        .json(json!({
            "template_id": "invoice_standard",
            "data": {
                "invoice_no": "INV_202612_0001",
                "client": "Acme Corp",
                "total": 50000000
            }
        }))
        .await;

    response.assert_ok().assert_header("content-type", "application/pdf");

    assert!(response.text().starts_with("%PDF-"));
}
