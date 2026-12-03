use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "kiln": env!("CARGO_PKG_VERSION"), "laravel": laravel::VERSION }))
    });

    route.fallback(async || laravel::abort(404));
}
