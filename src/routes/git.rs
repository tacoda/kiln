use laravel::routing::Router;

use crate::http::handlers::git;

pub fn routes(route: &mut Router) {
    route.get("/git/{repository}/{*path}", git::info_refs);
    route.post("/git/{repository}/{*path}", git::service);
}
