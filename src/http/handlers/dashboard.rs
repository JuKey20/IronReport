use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::config::iron_report::IronReport;
use crate::models::ReportBatch;
use crate::services::engine::TemplateStore;

#[derive(Serialize)]
struct DashboardStats {
    total_batches: usize,
    completed_batches: usize,
    active_batches: usize,
    failed_batches: usize,
}

#[derive(Serialize)]
struct EngineInfo {
    worker_threads: usize,
    max_payload_mb: usize,
    redis_stream: String,
    storage_disk: String,
}

pub async fn index(config: Section<IronReport>) -> laravel::Result<Page> {
    let recent_batches = ReportBatch::query()
        .order_by(ReportBatch::id.desc())
        .limit(10)
        .get()
        .await?;

    let all_batches = ReportBatch::query().get().await?;
    let stats = DashboardStats {
        total_batches: all_batches.len(),
        completed_batches: all_batches.iter().filter(|batch| batch.status == "completed").count(),
        active_batches: all_batches
            .iter()
            .filter(|batch| matches!(batch.status.as_str(), "queued" | "processing"))
            .count(),
        failed_batches: all_batches.iter().filter(|batch| batch.status == "failed").count(),
    };

    let store = TemplateStore::new(config.templates_path(), config.branding_path());
    let templates = store.list_templates();

    let engine = EngineInfo {
        worker_threads: config.worker_threads(),
        max_payload_mb: (config.max_payload_bytes / (1024 * 1024)).max(1),
        redis_stream: config.redis_stream.clone(),
        storage_disk: config.storage_disk.clone(),
    };

    Ok(inertia::render(
        "Dashboard/Index",
        props! {
            stats,
            engine,
            templates,
            recentBatches => recent_batches,
        },
    ))
}
