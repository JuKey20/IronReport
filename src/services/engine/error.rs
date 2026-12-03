use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("invalid template identifier '{0}': must match ^[a-z0-9_-]+$")]
    InvalidTemplateId(String),

    #[error("template '{0}' was not found")]
    TemplateNotFound(String),

    #[error("sandbox violation: access denied for path '{0}'")]
    SandboxViolation(String),

    #[error("failed to read engine asset at '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("typst compilation failed: {0}")]
    CompilationFailed(String),

    #[error("pdf export failed: {0}")]
    PdfExportFailed(String),

    #[error("render worker channel closed unexpectedly")]
    WorkerUnavailable,
}
