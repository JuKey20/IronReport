use std::collections::BTreeMap;

use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::iron_report::IronReport;
use crate::http::handlers::pdf_renders::{self, StorePdfRender};
use crate::services::engine::TemplateStore;

pub async fn index(config: Section<IronReport>) -> Page {
    let store = TemplateStore::new(config.templates_path(), config.branding_path());
    let templates = store.list_templates();
    let presets = default_presets();

    inertia::render(
        "Playground/Index",
        props! {
            templates,
            presets,
        },
    )
}

pub async fn store(config: Section<IronReport>, input: Valid<StorePdfRender>) -> Response {
    pdf_renders::store(config, input).await
}

fn default_presets() -> BTreeMap<String, Value> {
    let mut presets = BTreeMap::new();

    presets.insert(
        "audit_lha_summary".to_owned(),
        json!({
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
                "ringkasan_eksekutif": "Pemeriksaan atas kepatuhan operasional menunjukkan dua temuan utama yang membutuhkan tindak lanjut segera.",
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
        }),
    );

    presets.insert(
        "invoice_standard".to_owned(),
        json!({
            "document_metadata": {
                "title": "Monthly Tax Invoice",
                "author": "IronReport Billing",
                "confidential": false
            },
            "layout_options": {
                "paper_size": "a4",
                "orientation": "portrait"
            },
            "data": {
                "invoice_no": "INV_202612_0001",
                "date": "2026-12-03",
                "client": "Acme Corp",
                "total": 50000000
            }
        }),
    );

    presets
}
