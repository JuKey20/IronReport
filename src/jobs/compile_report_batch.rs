use laravel::queue::{Queueable, job};

use crate::actions::reports::{BatchPayload, process_batch};
use crate::config::iron_report::IronReport;

#[derive(Debug, Clone, Queueable)]
pub struct CompileReportBatch {
    pub payload: BatchPayload,
}

#[job]
impl CompileReportBatch {
    pub async fn handle(self) -> laravel::Result<()> {
        let config = laravel::config().section::<IronReport>().clone();

        process_batch(&config, self.payload).await?;

        Ok(())
    }
}
