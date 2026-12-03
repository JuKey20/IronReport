use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{pdf_renders, report_batches};
use crate::http::middleware::{authenticate_api_token, enforce_payload_limit};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .prefix("/v1")
        .middleware(authenticate_api_token)
        .middleware(enforce_payload_limit)
        .group(|route| {
            route.post("/render/pdf", pdf_renders::store);
            route.post("/render/batches", report_batches::store);
            route.get("/render/batches/{batch_id}", report_batches::show);
        });

    route.fallback(async || laravel::abort(404));
}
