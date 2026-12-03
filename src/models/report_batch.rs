use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use uuid::Uuid;

#[model]
pub struct ReportBatch {
    pub id: u64,
    pub batch_id: String,
    pub organization_id: String,
    pub template_id: String,
    #[default]
    pub status: String,
    #[default]
    pub total_items: i32,
    #[default]
    pub completed_items: i32,
    #[default]
    pub bundle_as_zip: bool,
    pub storage_prefix: Option<String>,
    pub output_path: Option<String>,
    pub error_message: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ReportBatch)]
pub struct ReportBatchFactory;

impl ReportBatchFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ReportBatch> {
        create!(ReportBatch {
            batch_id: format!("batch_{}", Uuid::now_v7().simple()),
            organization_id: "org_enterprise_01".to_owned(),
            template_id: "invoice_standard".to_owned(),
            status: "queued".to_owned(),
            total_items: 2,
            completed_items: 0,
            bundle_as_zip: true,
            storage_prefix: Some("invoices/2026/12/".to_owned()),
        })
    }

    pub fn completed(self, output_path: impl Into<String>) -> Self {
        let path = output_path.into();
        self.state(move |batch, _| {
            batch
                .status("completed")
                .completed_items(2)
                .output_path(Some(path.clone()))
        })
    }

    pub fn failed(self, reason: impl Into<String>) -> Self {
        let message = reason.into();
        self.state(move |batch, _| batch.status("failed").error_message(Some(message.clone())))
    }
}
