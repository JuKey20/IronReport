use std::sync::OnceLock;

use metrics::{counter, gauge, histogram};
use metrics_exporter_prometheus::{PrometheusBuilder, PrometheusHandle};

static PROMETHEUS_HANDLE: OnceLock<PrometheusHandle> = OnceLock::new();

pub fn init_prometheus() -> &'static PrometheusHandle {
    PROMETHEUS_HANDLE.get_or_init(|| {
        let handle = PrometheusBuilder::new()
            .install_recorder()
            .expect("failed to install prometheus metrics recorder");

        // Pre-register the active compilations gauge so `/metrics` always exposes it...
        gauge!("ironreport_active_compilations").set(0.0);

        handle
    })
}

pub fn render_prometheus() -> String {
    init_prometheus().render()
}

pub struct ActiveCompilationGuard;

impl ActiveCompilationGuard {
    pub fn enter() -> Self {
        let _ = init_prometheus();
        gauge!("ironreport_active_compilations").increment(1.0);
        Self
    }
}

impl Drop for ActiveCompilationGuard {
    fn drop(&mut self) {
        gauge!("ironreport_active_compilations").decrement(1.0);
    }
}

pub fn record_render(template_id: &str, pages: usize, duration_secs: f64) {
    let _ = init_prometheus();
    histogram!(
        "ironreport_render_duration_seconds",
        "template_id" => template_id.to_owned(),
    )
    .record(duration_secs);
    counter!(
        "ironreport_pages_rendered_total",
        "template_id" => template_id.to_owned(),
    )
    .increment(pages as u64);
}
