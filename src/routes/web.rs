use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{batch_monitor, dashboard, metrics, playground, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/dashboard", dashboard::index);
    route.get("/playground", playground::index);
    route.post("/playground/render", playground::store);
    route.get("/batches", batch_monitor::index);
    route.get("/healthz", metrics::health);
    route.get("/metrics", metrics::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
