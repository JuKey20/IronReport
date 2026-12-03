use std::path::PathBuf;

use app::services::engine::{EngineError, FontCache, TemplateStore};

#[test]
fn font_cache_loads_embedded_fonts_into_memory() {
    let cache = FontCache::load_from_dir(&PathBuf::from("assets/fonts"));

    assert!(!cache.is_empty());
    assert!(cache.font(0).is_some());
    assert!(cache.font(cache.len() + 10).is_none());
}

#[test]
fn template_store_validates_template_id_strictly() {
    assert!(TemplateStore::validate_template_id("audit_lha_summary").is_ok());
    assert!(TemplateStore::validate_template_id("invoice-standard-01").is_ok());

    for invalid in [
        "",
        "../etc/passwd",
        "subdir/template",
        "/absolute/path",
        "AuditUpper",
        "with space",
        "file.typ",
        "null\0byte",
    ] {
        let err = TemplateStore::validate_template_id(invalid).unwrap_err();
        assert!(
            matches!(err, EngineError::InvalidTemplateId(_)),
            "expected InvalidTemplateId for '{invalid}', got {err:?}"
        );
    }
}

#[test]
fn template_store_blocks_path_traversal_and_reads_branding_asset() {
    let store = TemplateStore::new(PathBuf::from("templates"), PathBuf::from("assets/branding"));

    let err = store.resolve_virtual_path("../Cargo.toml").unwrap_err();
    assert!(matches!(err, EngineError::SandboxViolation(_)));

    let err = store.resolve_virtual_path("branding/../../Cargo.toml").unwrap_err();
    assert!(matches!(err, EngineError::SandboxViolation(_)));

    let logo = store
        .read_virtual_bytes("branding/logo_placeholder.svg")
        .expect("branding placeholder should be readable inside sandbox");
    assert!(String::from_utf8_lossy(&logo).contains("<svg"));
}
