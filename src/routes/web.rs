use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{metrics, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/healthz", metrics::health);
    route.get("/metrics", metrics::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
