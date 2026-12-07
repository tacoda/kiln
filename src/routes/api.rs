use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "kiln": env!("CARGO_PKG_VERSION"), "laravel": laravel::VERSION }))
    });

    route.get("/repositories", api::repositories);
    route.get("/builds/{build}", api::build);

    route.fallback(async || laravel::abort(404));
}
