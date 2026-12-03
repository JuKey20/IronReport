use serde::{Deserialize, Serialize};
use serde_json::Value;

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct BatchStorageDestination {
    #[serde(rename = "type", default = "default_storage_type")]
    pub kind: String,
    pub bucket: Option<String>,
    #[serde(default)]
    pub prefix: String,
}

fn default_storage_type() -> String {
    "s3".to_owned()
}

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct BatchItem {
    #[validate(required, max_length(255))]
    pub file_name: String,
    pub data: Value,
}

#[laravel::input]
#[derive(Debug, Clone, Serialize)]
pub struct BatchNotification {
    #[validate(required, url)]
    pub webhook_url: String,
    pub auth_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchPayload {
    pub batch_id: String,
    pub organization_id: String,
    pub template_id: String,
    pub storage_destination: Option<BatchStorageDestination>,
    #[serde(default)]
    pub bundle_as_zip: bool,
    pub zip_filename: Option<String>,
    pub items: Vec<BatchItem>,
    pub notification: Option<BatchNotification>,
    pub pdf_standard: Option<String>,
}
