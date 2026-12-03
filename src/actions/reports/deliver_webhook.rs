use laravel::http::client;
use laravel::time::ToSpan;
use serde::Serialize;

use super::batch_types::BatchNotification;

#[derive(Debug, Clone, Serialize)]
pub struct BatchWebhookEvent {
    pub batch_id: String,
    pub organization_id: String,
    pub status: String,
    pub total_items: usize,
    pub completed_items: usize,
    pub output_path: Option<String>,
    pub uploaded_files: Vec<String>,
    pub error_message: Option<String>,
}

pub async fn deliver_webhook(notification: &BatchNotification, event: &BatchWebhookEvent) -> laravel::Result<()> {
    let mut request = client::post(&notification.webhook_url)
        .timeout(10.seconds())
        .json(event);

    if let Some(token) = notification.auth_token.as_deref().filter(|value| !value.is_empty()) {
        request = request.token(token);
    }

    let response = request.await?;

    if !response.successful() {
        tracing::warn!(
            batch_id = %event.batch_id,
            webhook_url = %notification.webhook_url,
            status = %response.status(),
            "batch completion webhook returned non-2xx status",
        );
    }

    Ok(())
}
