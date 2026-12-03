use app::config::iron_report::IronReport;
use app::services::engine::{PdfRenderer, RenderRequest};
use laravel::testing::prelude::*;

const TEST_API_TOKEN: &str = "ir_concurrency_test_token";

fn configured_app() -> Application {
    app::testing::configure()
        .with_env("IRONREPORT_API_TOKEN", TEST_API_TOKEN)
        .create()
}

#[laravel::test(app = configured_app)]
async fn concurrent_engine_renders_succeed_without_deadlock_or_drift(_app: Application) {
    let app_config = laravel::config();
    let config = app_config.section::<IronReport>();
    let renderer = PdfRenderer::from_config(config).expect("renderer");

    let mut handles = Vec::with_capacity(12);
    for idx in 0..12 {
        let r = renderer.clone();
        let req = RenderRequest::new(
            "invoice_standard",
            json!({
                "document_metadata": { "title": format!("Concurrent Invoice #{idx}") },
                "data": {
                    "invoice_no": format!("INV-CONC-{idx:03}"),
                    "client": format!("Client {idx}"),
                    "total": 1_000_000 * (idx + 1)
                }
            }),
        );
        handles.push(laravel::task::spawn(async move { r.render(req).await }));
    }

    for handle in handles {
        let output = handle
            .await
            .expect("task should not panic")
            .expect("render should succeed");
        assert!(output.bytes.starts_with(b"%PDF-"));
        assert_eq!(output.page_count, 1);
    }
}

#[laravel::test(app = configured_app)]
async fn large_multi_page_audit_report_renders_cleanly_over_http(app: Application) {
    let findings: Vec<_> = (1..=120)
        .map(|i| {
            json!({
                "kode": format!("T-{i:03}"),
                "judul": format!("Temuan Audit Operasional Unit #{i}"),
                "bobot": if i % 3 == 0 { "TINGGI" } else if i % 2 == 0 { "SEDANG" } else { "RENDAH" },
                "nominal": 500_000.0 * f64::from(i),
                "rekomendasi": "Terapkan validasi otomatis dan rekonsiliasi harian."
            })
        })
        .collect();

    let response = app
        .post("/api/v1/render/pdf")
        .token(TEST_API_TOKEN)
        .json(json!({
            "template_id": "audit_lha_summary",
            "pdf_standard": "pdf-a-2b",
            "document_metadata": {
                "title": "Laporan Hasil Audit Tahunan (120 Temuan)",
                "author": "Inspektorat Internal",
                "confidential": true
            },
            "data": {
                "nomor_lha": "LHA/2026/XII/9999",
                "tanggal_terbit": "2026-12-03",
                "tim_audit": {
                    "katim": "Adjie Bintang",
                    "anggota": ["Rian Pratama", "Siti Nurhaliza"]
                },
                "ringkasan_eksekutif": "Pengujian stres dokumen audit berukuran besar dengan 120 temuan.",
                "daftar_temuan": findings
            }
        }))
        .await;

    response
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header("x-ironreport-pdf-standard", "pdf-a-2b");

    let pages: usize = response
        .header("x-ironreport-pages")
        .expect("pages header")
        .parse()
        .expect("numeric page count");

    assert!(pages >= 4, "expected >= 4 pages for 120 findings, got {pages}");
    assert!(response.text().starts_with("%PDF-"));
}
