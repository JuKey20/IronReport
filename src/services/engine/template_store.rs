use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use regex::Regex;

use super::error::EngineError;

static TEMPLATE_ID_REGEX: OnceLock<Regex> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct TemplateStore {
    templates_root: PathBuf,
    branding_root: PathBuf,
}

impl TemplateStore {
    pub fn new(templates_root: PathBuf, branding_root: PathBuf) -> Self {
        Self {
            templates_root: canonicalize_or_keep(templates_root),
            branding_root: canonicalize_or_keep(branding_root),
        }
    }

    pub fn validate_template_id(template_id: &str) -> Result<(), EngineError> {
        let regex = TEMPLATE_ID_REGEX.get_or_init(|| Regex::new(r"^[a-z0-9_-]+$").expect("valid template_id regex"));

        if regex.is_match(template_id) {
            Ok(())
        } else {
            Err(EngineError::InvalidTemplateId(template_id.to_owned()))
        }
    }

    pub fn load_template(&self, template_id: &str) -> Result<String, EngineError> {
        Self::validate_template_id(template_id)?;

        let relative = format!("{template_id}.typ");
        let resolved = self.resolve_under(&self.templates_root, Path::new(&relative))?;

        if !resolved.is_file() {
            return Err(EngineError::TemplateNotFound(template_id.to_owned()));
        }

        fs::read_to_string(&resolved).map_err(|source| EngineError::Io { path: resolved, source })
    }

    pub fn list_templates(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.templates_root) else {
            return Vec::new();
        };

        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "typ"))
            .filter_map(|path| path.file_stem().and_then(|stem| stem.to_str()).map(str::to_owned))
            .filter(|name| Self::validate_template_id(name).is_ok())
            .collect();

        names.sort();
        names
    }

    pub fn read_virtual_bytes(&self, virtual_path: &str) -> Result<Vec<u8>, EngineError> {
        let resolved = self.resolve_virtual_path(virtual_path)?;

        fs::read(&resolved).map_err(|source| EngineError::Io { path: resolved, source })
    }

    pub fn read_virtual_text(&self, virtual_path: &str) -> Result<String, EngineError> {
        let resolved = self.resolve_virtual_path(virtual_path)?;

        fs::read_to_string(&resolved).map_err(|source| EngineError::Io { path: resolved, source })
    }

    pub fn resolve_virtual_path(&self, virtual_path: &str) -> Result<PathBuf, EngineError> {
        if virtual_path.is_empty() || virtual_path.contains('\0') {
            return Err(EngineError::SandboxViolation(virtual_path.to_owned()));
        }

        let trimmed = virtual_path.trim_start_matches('/');

        if let Some(branding_rel) = trimmed.strip_prefix("branding/") {
            return self.resolve_under(&self.branding_root, Path::new(branding_rel));
        }

        self.resolve_under(&self.templates_root, Path::new(trimmed))
    }

    fn resolve_under(&self, root: &Path, relative: &Path) -> Result<PathBuf, EngineError> {
        let mut clean = PathBuf::new();

        for component in relative.components() {
            match component {
                Component::Normal(part) => clean.push(part),
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(EngineError::SandboxViolation(relative.display().to_string()));
                }
            }
        }

        if clean.as_os_str().is_empty() {
            return Err(EngineError::SandboxViolation(relative.display().to_string()));
        }

        let candidate = root.join(&clean);

        if !candidate.exists() {
            return Err(EngineError::TemplateNotFound(clean.display().to_string()));
        }

        let canonical_root = canonicalize_or_keep(root.to_path_buf());
        let canonical_candidate = fs::canonicalize(&candidate).map_err(|source| EngineError::Io {
            path: candidate,
            source,
        })?;

        if !canonical_candidate.starts_with(&canonical_root) {
            return Err(EngineError::SandboxViolation(relative.display().to_string()));
        }

        Ok(canonical_candidate)
    }
}

fn canonicalize_or_keep(path: PathBuf) -> PathBuf {
    fs::canonicalize(&path).unwrap_or(path)
}
