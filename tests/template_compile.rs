use app::config::iron_report::IronReport;
use app::services::engine::{PdfRenderer, RenderRequest};
use laravel::testing::prelude::*;
use typst::foundations::Datetime;

fn renderer_from_app() -> PdfRenderer {
    let app_config = laravel::config();
    let config = app_config.section::<IronReport>();
    PdfRenderer::from_config(config).expect("renderer from app config")
}

#[laravel::test]
async fn compiles_audit_lha_summary_prd_payload(_app: Application) {
    let renderer = renderer_from_app();
    let payload = json!({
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
            "ringkasan_eksekutif": "Pemeriksaan atas kepatuhan operasional menunjukkan beberapa area yang perlu perbaikan segera.",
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
    });

    let output = renderer
        .render(RenderRequest::new("audit_lha_summary", payload).with_today(Datetime::from_ymd(2026, 12, 3).unwrap()))
        .await
        .expect("audit_lha_summary should compile");

    assert!(output.bytes.starts_with(b"%PDF-"));
    assert_eq!(output.page_count, 1);
}

#[laravel::test]
async fn audit_lha_summary_flows_across_multiple_pages(_app: Application) {
    let renderer = renderer_from_app();
    let findings: Vec<_> = (1..=45)
        .map(|i| {
            json!({
                "kode": format!("T-{i:02}"),
                "judul": format!("Temuan Kepatuhan Operasional Cabang #{i}"),
                "bobot": if i % 3 == 0 { "TINGGI" } else if i % 2 == 0 { "SEDANG" } else { "RENDAH" },
                "nominal": 1_500_000.0 * f64::from(i),
                "rekomendasi": "Lakukan rekonsiliasi berkala dan otomatisasi persetujuan transaksi."
            })
        })
        .collect();

    let payload = json!({
        "document_metadata": {
            "title": "Laporan Audit Multi-Halaman",
            "author": "Inspektorat Internal",
            "confidential": false
        },
        "data": {
            "nomor_lha": "LHA/2026/XII/0099",
            "tanggal_terbit": "2026-12-03",
            "tim_audit": {
                "katim": "Adjie Bintang",
                "anggota": ["Rian Pratama"]
            },
            "ringkasan_eksekutif": "Pengujian alur tabel multi-halaman dengan header berulang.",
            "daftar_temuan": findings
        }
    });

    let output = renderer
        .render(RenderRequest::new("audit_lha_summary", payload))
        .await
        .expect("multi-page audit_lha_summary should compile");

    assert!(output.bytes.starts_with(b"%PDF-"));
    assert!(
        output.page_count > 1,
        "expected multi-page PDF, got {} page(s)",
        output.page_count
    );
}

#[laravel::test]
async fn compiles_invoice_standard_prd_payload(_app: Application) {
    let renderer = renderer_from_app();
    let payload = json!({
        "document_metadata": {
            "title": "Monthly Tax Invoice",
            "author": "IronReport Billing"
        },
        "data": {
            "invoice_no": "INV_202612_0001",
            "date": "2026-12-03",
            "client": "Acme Corp",
            "total": 50000000
        }
    });

    let output = renderer
        .render(RenderRequest::new("invoice_standard", payload))
        .await
        .expect("invoice_standard should compile");

    assert!(output.bytes.starts_with(b"%PDF-"));
    assert_eq!(output.page_count, 1);
}
