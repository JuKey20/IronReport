use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use app::services::engine::{EngineError, FontCache, PdfRenderer, RenderRequest, TemplateStore};
use laravel::testing::prelude::*;
use typst::foundations::Datetime;

fn create_temp_renderer(template_name: &str, source: &str) -> (PdfRenderer, PathBuf) {
    let dir = std::env::temp_dir().join(format!("ironreport_test_{}_{}", template_name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp template dir");
    fs::write(dir.join(format!("{template_name}.typ")), source).expect("write temp template");

    let fonts = FontCache::global(&PathBuf::from("assets/fonts"));
    let store = Arc::new(TemplateStore::new(dir.clone(), PathBuf::from("assets/branding")));

    (PdfRenderer::new(fonts, store, 2), dir)
}

#[laravel::test]
async fn renders_typst_template_with_json_payload_to_valid_pdf(_app: Application) {
    let (renderer, dir) = create_temp_renderer(
        "hello_report",
        r#"
#let data = json("/data.json")
#set page(paper: "a4")
= #data.title
Prepared for #data.organization.
"#,
    );

    let request = RenderRequest::new(
        "hello_report",
        json!({
            "title": "IronReport Smoke Test",
            "organization": "PT Maju Bersama"
        }),
    )
    .with_today(Datetime::from_ymd(2026, 12, 3).unwrap());

    let output = renderer.render(request).await.expect("render should succeed");

    assert!(output.bytes.starts_with(b"%PDF-"));
    assert_eq!(output.page_count, 1);
    assert!(output.duration_ms >= 0.0);

    let _ = fs::remove_dir_all(&dir);
}

#[laravel::test]
async fn identical_inputs_produce_deterministic_pdf_bytes(_app: Application) {
    let (renderer, dir) = create_temp_renderer(
        "deterministic_report",
        r#"
#let data = json("/data.json")
#set document(title: data.title, date: datetime(year: 2026, month: 12, day: 3))
= #data.title
Value: #data.amount
"#,
    );

    let fixed_date = Datetime::from_ymd(2026, 12, 3).unwrap();
    let payload = json!({ "title": "Deterministic Audit", "amount": 42000 });

    let first = renderer
        .render(RenderRequest::new("deterministic_report", payload.clone()).with_today(fixed_date))
        .await
        .expect("first render");

    let second = renderer
        .render(RenderRequest::new("deterministic_report", payload).with_today(fixed_date))
        .await
        .expect("second render");

    assert_eq!(first.bytes, second.bytes);

    let _ = fs::remove_dir_all(&dir);
}

#[laravel::test]
async fn syntax_error_maps_to_compilation_failed_error(_app: Application) {
    let (renderer, dir) = create_temp_renderer("broken_report", "#let x = (1 +");

    let err = renderer
        .render(RenderRequest::new("broken_report", json!({})).with_today(Datetime::from_ymd(2026, 12, 3).unwrap()))
        .await
        .unwrap_err();

    assert!(matches!(err, EngineError::CompilationFailed(_)));

    let _ = fs::remove_dir_all(&dir);
}
