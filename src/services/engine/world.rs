use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

use super::error::EngineError;
use super::font_cache::FontCache;
use super::template_store::TemplateStore;

static STANDARD_LIBRARY: OnceLock<LazyHash<Library>> = OnceLock::new();

pub struct IronReportWorld {
    fonts: Arc<FontCache>,
    templates: Arc<TemplateStore>,
    main_id: FileId,
    main_source: Source,
    virtual_files: HashMap<String, Bytes>,
    today: Datetime,
}

impl IronReportWorld {
    pub fn new(
        template_id: &str,
        payload_json: Vec<u8>,
        extra_files: HashMap<String, Vec<u8>>,
        fonts: Arc<FontCache>,
        templates: Arc<TemplateStore>,
        today: Datetime,
    ) -> Result<Self, EngineError> {
        let source_text = templates.load_template(template_id)?;
        let vpath = VirtualPath::new(format!("{template_id}.typ"))
            .map_err(|_| EngineError::InvalidTemplateId(template_id.to_owned()))?;
        let main_id = RootedPath::new(VirtualRoot::Project, vpath).intern();
        let main_source = Source::new(main_id, source_text);

        let mut virtual_files = HashMap::with_capacity(extra_files.len() + 1);
        virtual_files.insert("data.json".to_owned(), Bytes::new(payload_json));

        for (path, bytes) in extra_files {
            let normalized = path.trim_start_matches('/').to_owned();
            virtual_files.insert(normalized, Bytes::new(bytes));
        }

        Ok(Self {
            fonts,
            templates,
            main_id,
            main_source,
            virtual_files,
            today,
        })
    }

    fn resolve_project_vpath(id: FileId) -> FileResult<String> {
        if !matches!(id.root(), VirtualRoot::Project) {
            return Err(FileError::AccessDenied);
        }

        Ok(id.vpath().get_without_slash().to_owned())
    }
}

impl World for IronReportWorld {
    fn library(&self) -> &LazyHash<Library> {
        STANDARD_LIBRARY.get_or_init(|| LazyHash::new(Library::default()))
    }

    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }

    fn main(&self) -> FileId {
        self.main_id
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main_id {
            return Ok(self.main_source.clone());
        }

        let vpath = Self::resolve_project_vpath(id)?;
        let text = self
            .templates
            .read_virtual_text(&vpath)
            .map_err(map_engine_file_error)?;

        Ok(Source::new(id, text))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main_id {
            return Ok(Bytes::from_string(self.main_source.text().to_owned()));
        }

        let vpath = Self::resolve_project_vpath(id)?;
        let normalized = vpath.trim_start_matches('/');

        if let Some(bytes) = self.virtual_files.get(normalized) {
            return Ok(bytes.clone());
        }

        let bytes = self
            .templates
            .read_virtual_bytes(normalized)
            .map_err(map_engine_file_error)?;

        Ok(Bytes::new(bytes))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.font(index)
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        Some(self.today)
    }
}

fn map_engine_file_error(error: EngineError) -> FileError {
    match error {
        EngineError::SandboxViolation(_) | EngineError::InvalidTemplateId(_) => FileError::AccessDenied,
        EngineError::TemplateNotFound(path) => FileError::NotFound(path.into()),
        EngineError::Io { path, source } => FileError::from_io(source, &path),
        other => FileError::Other(Some(other.to_string().into())),
    }
}
