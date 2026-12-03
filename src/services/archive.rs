use async_zip::tokio::write::ZipFileWriter;
use async_zip::{Compression, ZipEntryBuilder};

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("invalid archive entry name '{0}'")]
    InvalidEntryName(String),

    #[error("failed to write zip archive: {0}")]
    Zip(#[from] async_zip::error::ZipError),
}

#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

pub fn sanitize_entry_name(raw: &str) -> Result<String, ArchiveError> {
    let trimmed = raw.trim();

    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err(ArchiveError::InvalidEntryName(raw.to_owned()));
    }

    Ok(trimmed.to_owned())
}

pub async fn bundle_zip(entries: &[ArchiveEntry]) -> Result<Vec<u8>, ArchiveError> {
    let mut buffer = Vec::new();
    let mut writer = ZipFileWriter::with_tokio(&mut buffer);

    for entry in entries {
        let safe_name = sanitize_entry_name(&entry.file_name)?;
        let builder = ZipEntryBuilder::new(safe_name.into(), Compression::Deflate);
        writer.write_entry_whole(builder, &entry.bytes).await?;
    }

    writer.close().await?;

    Ok(buffer)
}
