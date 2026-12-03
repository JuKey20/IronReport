use laravel::storage;

use crate::services::archive::{ArchiveEntry, ArchiveError, bundle_zip, sanitize_entry_name};

#[derive(Debug, Clone)]
pub struct UploadedBatch {
    pub primary_path: String,
    pub uploaded_files: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    #[error(transparent)]
    Archive(#[from] ArchiveError),

    #[error("invalid storage prefix '{0}'")]
    InvalidPrefix(String),

    #[error("storage error: {0}")]
    Storage(String),
}

impl From<laravel::Error> for UploadError {
    fn from(err: laravel::Error) -> Self {
        Self::Storage(err.to_string())
    }
}

pub async fn upload_artifacts(
    disk_name: &str,
    prefix: &str,
    bundle_as_zip: bool,
    zip_filename: Option<&str>,
    entries: &[ArchiveEntry],
) -> Result<UploadedBatch, UploadError> {
    let clean_prefix = sanitize_prefix(prefix)?;
    let disk = storage::disk(disk_name)?;

    if bundle_as_zip {
        let archive_name = sanitize_entry_name(zip_filename.unwrap_or("reports.zip"))?;
        let zip_bytes = bundle_zip(entries).await?;
        let target_path = join_prefix(&clean_prefix, &archive_name);

        disk.put(&target_path, zip_bytes).await?;

        return Ok(UploadedBatch {
            primary_path: target_path.clone(),
            uploaded_files: vec![target_path],
        });
    }

    let mut uploaded_files = Vec::with_capacity(entries.len());

    for entry in entries {
        let safe_name = sanitize_entry_name(&entry.file_name)?;
        let target_path = join_prefix(&clean_prefix, &safe_name);
        disk.put(&target_path, entry.bytes.as_slice()).await?;
        uploaded_files.push(target_path);
    }

    Ok(UploadedBatch {
        primary_path: clean_prefix,
        uploaded_files,
    })
}

fn sanitize_prefix(prefix: &str) -> Result<String, UploadError> {
    let trimmed = prefix.trim().trim_matches('/');

    if trimmed.contains("..") || trimmed.contains('\\') || trimmed.contains('\0') {
        return Err(UploadError::InvalidPrefix(prefix.to_owned()));
    }

    Ok(trimmed.to_owned())
}

fn join_prefix(prefix: &str, file_name: &str) -> String {
    if prefix.is_empty() {
        file_name.to_owned()
    } else {
        format!("{prefix}/{file_name}")
    }
}
