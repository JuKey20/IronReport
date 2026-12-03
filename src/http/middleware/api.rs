use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::config::iron_report::IronReport;

#[middleware]
pub async fn authenticate_api_token(request: Request, next: Next) -> Response {
    let expected = laravel::config()
        .section::<IronReport>()
        .api_token
        .clone()
        .filter(|token| !token.is_empty());

    let provided = request.bearer_token().or_else(|| request.header("x-api-key"));

    match (expected, provided) {
        (Some(expected), Some(provided)) if constant_time_eq(expected.as_bytes(), provided.as_bytes()) => {
            next.run(request).await
        }
        _ => (StatusCode::UNAUTHORIZED, Json(json!({ "message": "Unauthenticated." }))).into_response(),
    }
}

#[middleware]
pub async fn enforce_payload_limit(request: Request, next: Next) -> Response {
    let max_bytes = laravel::config().section::<IronReport>().max_payload_bytes;

    let declared_too_large = request
        .header("content-length")
        .and_then(|value| value.parse::<usize>().ok())
        .is_some_and(|len| len > max_bytes);

    let body_too_large = request.content().is_some_and(|content| content.len() > max_bytes);

    if declared_too_large || body_too_large {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({
                "message": "Request payload exceeds the maximum allowed size.",
                "max_bytes": max_bytes,
            })),
        )
            .into_response();
    }

    next.run(request).await
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    let mut diff = 0u8;
    for (&a, &b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }

    diff == 0
}
