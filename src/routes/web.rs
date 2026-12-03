use laravel::auth::Authenticate;
use laravel::auth::RedirectIfAuthenticated;
use laravel::prelude::*;

use crate::http::handlers::{
    builds, issue_comments, issues, mirrors, pull_request_merges, pull_requests, repositories, social,
};

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/", repositories::index);
        route.post("/repositories", repositories::store);
        route.get("/repositories/{repository}", repositories::show);

        route.get("/repositories/{repository}/issues", issues::index);
        route.post("/repositories/{repository}/issues", issues::store);
        route.get("/issues/{issue}", issues::show);
        route.put("/issues/{issue}", issues::update);
        route.post("/issues/{issue}/comments", issue_comments::store);

        route.get("/repositories/{repository}/pull-requests", pull_requests::index);
        route.post("/repositories/{repository}/pull-requests", pull_requests::store);
        route.get("/pull-requests/{pull_request}", pull_requests::show);
        route.post("/pull-requests/{pull_request}/merges", pull_request_merges::store);

        route.post("/repositories/{repository}/mirrors", mirrors::store);
        route.delete("/repositories/{repository}/mirrors", mirrors::destroy);

        route.get("/builds/{build}", builds::show);
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/auth/{provider}/redirect", social::redirect);
        route.get("/auth/{provider}/callback", social::callback);
    });

    route.get("/login", social::show_login);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<laravel::http::middleware::PreventRequestForgery>();
}
