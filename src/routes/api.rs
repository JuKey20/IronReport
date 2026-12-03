use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::pdf_renders;
use crate::http::middleware::{authenticate_api_token, enforce_payload_limit};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .prefix("/v1")
        .middleware(authenticate_api_token)
        .middleware(enforce_payload_limit)
        .group(|route| {
            route.post("/render/pdf", pdf_renders::store);
        });

    route.fallback(async || laravel::abort(404));
}
