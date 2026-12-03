use app::actions::reports::upload_artifacts;
use app::services::archive::{ArchiveEntry, ArchiveError, bundle_zip};
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn bundle_zip_creates_valid_archive_and_blocks_zip_slip(_app: Application) {
    let entries = vec![
        ArchiveEntry {
            file_name: "INV_0001.pdf".to_owned(),
            bytes: b"%PDF-1.7 sample 1".to_vec(),
        },
        ArchiveEntry {
            file_name: "INV_0002.pdf".to_owned(),
            bytes: b"%PDF-1.7 sample 2".to_vec(),
        },
    ];

    let zip_bytes = bundle_zip(&entries).await.expect("zip bundle should succeed");
    assert!(zip_bytes.starts_with(b"PK\x03\x04"));

    let bad_entries = vec![ArchiveEntry {
        file_name: "../escape.pdf".to_owned(),
        bytes: b"bad".to_vec(),
    }];

    let err = bundle_zip(&bad_entries).await.unwrap_err();
    assert!(matches!(err, ArchiveError::InvalidEntryName(_)));
}

#[laravel::test]
async fn upload_artifacts_supports_zip_bundle_and_per_file_modes(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("s3")?;
    let entries = vec![
        ArchiveEntry {
            file_name: "INV_202612_0001.pdf".to_owned(),
            bytes: b"%PDF-1.7 one".to_vec(),
        },
        ArchiveEntry {
            file_name: "INV_202612_0002.pdf".to_owned(),
            bytes: b"%PDF-1.7 two".to_vec(),
        },
    ];

    let bundled = upload_artifacts(
        "s3",
        "invoices/2026/12/",
        true,
        Some("invoices_december_2026.zip"),
        &entries,
    )
    .await
    .expect("zip upload should succeed");

    assert_eq!(bundled.primary_path, "invoices/2026/12/invoices_december_2026.zip");
    disk.assert_exists("invoices/2026/12/invoices_december_2026.zip").await;

    let individual = upload_artifacts("s3", "invoices/individual/", false, None, &entries)
        .await
        .expect("per-file upload should succeed");

    assert_eq!(individual.uploaded_files.len(), 2);
    disk.assert_exists("invoices/individual/INV_202612_0001.pdf").await;
    disk.assert_exists("invoices/individual/INV_202612_0002.pdf").await;

    Ok(())
}
