use laravel::prelude::*;
use serde_json::json;

use crate::services::metrics;

pub async fn index() -> Response {
    metrics::render_prometheus()
        .with_header("content-type", "text/plain; version=0.0.4; charset=utf-8")
        .into_response()
}

pub async fn health() -> Response {
    Json(json!({
        "status": "ok",
        "service": "iron-report",
    }))
    .into_response()
}
