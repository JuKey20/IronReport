use std::fs;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use typst::foundations::Bytes;
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;

static GLOBAL_FONT_CACHE: OnceLock<Arc<FontCache>> = OnceLock::new();

pub struct FontCache {
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    custom_count: usize,
}

impl FontCache {
    pub fn global(fonts_dir: &Path) -> Arc<Self> {
        Arc::clone(GLOBAL_FONT_CACHE.get_or_init(|| Arc::new(Self::load_from_dir(fonts_dir))))
    }

    pub fn load_from_dir(fonts_dir: &Path) -> Self {
        let mut book = FontBook::new();
        let mut fonts = Vec::new();
        let mut custom_count = 0;

        if fonts_dir.is_dir() {
            collect_directory_fonts(fonts_dir, &mut book, &mut fonts, &mut custom_count);
        }

        for data in typst_assets::fonts() {
            let bytes = Bytes::new(data);
            for font in Font::iter(bytes) {
                book.push(font.info().clone());
                fonts.push(font);
            }
        }

        Self {
            book: LazyHash::new(book),
            fonts,
            custom_count,
        }
    }

    pub fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    pub fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    pub fn len(&self) -> usize {
        self.fonts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }

    pub fn custom_count(&self) -> usize {
        self.custom_count
    }
}

fn collect_directory_fonts(dir: &Path, book: &mut FontBook, fonts: &mut Vec<Font>, custom_count: &mut usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_directory_fonts(&path, book, fonts, custom_count);
            continue;
        }

        if !is_font_file(&path) {
            continue;
        }

        let Ok(raw) = fs::read(&path) else {
            tracing::warn!(path = %path.display(), "skipping unreadable font file");
            continue;
        };

        let bytes = Bytes::new(raw);
        for font in Font::iter(bytes) {
            book.push(font.info().clone());
            fonts.push(font);
            *custom_count += 1;
        }
    }
}

fn is_font_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };

    matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc" | "otc")
}
