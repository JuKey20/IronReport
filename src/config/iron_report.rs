use std::path::PathBuf;

use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct IronReport {
    #[env("IRONREPORT_TEMPLATES_DIR", default = "templates")]
    pub templates_dir: String,

    #[env("IRONREPORT_FONTS_DIR", default = "assets/fonts")]
    pub fonts_dir: String,

    #[env("IRONREPORT_BRANDING_DIR", default = "assets/branding")]
    pub branding_dir: String,

    #[env("IRONREPORT_MAX_PAYLOAD_BYTES", default = 10485760)]
    pub max_payload_bytes: usize,

    #[env("IRONREPORT_RENDER_THREADS", default = 0)]
    pub render_threads: usize,

    #[env("IRONREPORT_REDIS_STREAM", default = "report:jobs")]
    pub redis_stream: String,

    #[env("IRONREPORT_REDIS_GROUP", default = "ironreport-workers")]
    pub redis_group: String,

    #[env("IRONREPORT_STORAGE_DISK", default = "s3")]
    pub storage_disk: String,

    #[env("IRONREPORT_API_TOKEN")]
    pub api_token: Option<String>,
}

impl IronReport {
    pub fn templates_path(&self) -> PathBuf {
        resolve_app_path(&self.templates_dir)
    }

    pub fn fonts_path(&self) -> PathBuf {
        resolve_app_path(&self.fonts_dir)
    }

    pub fn branding_path(&self) -> PathBuf {
        resolve_app_path(&self.branding_dir)
    }

    pub fn worker_threads(&self) -> usize {
        if self.render_threads > 0 {
            return self.render_threads;
        }

        std::thread::available_parallelism().map(usize::from).unwrap_or(4)
    }
}

fn resolve_app_path(path: &str) -> PathBuf {
    let candidate = PathBuf::from(path);

    if candidate.is_absolute() {
        candidate
    } else {
        laravel::config().app.base_path.join(path)
    }
}
