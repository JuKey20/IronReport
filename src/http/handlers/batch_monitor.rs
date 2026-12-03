use laravel::inertia::{self, Page, props};

use crate::models::ReportBatch;

pub async fn index() -> laravel::Result<Page> {
    let batches = ReportBatch::query()
        .order_by(ReportBatch::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render("Batches/Index", props! { batches }))
}
