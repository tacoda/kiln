use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    agent_runs, auth, builds, issue_comments, issues, mirror_syncs, mirrors, pull_request_merges, pull_requests,
    repositories, settings,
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
        route.post("/repositories/{repository}/mirror-syncs", mirror_syncs::store);

        route.get("/builds/{build}", builds::show);
        route.post("/builds/{build}/agent-runs", agent_runs::store);
        route.get("/agent-runs/{agent_run}", agent_runs::show);

        route.get("/settings", settings::show);
        route.post("/settings/tokens", settings::store);
        route.post("/settings/llm", settings::store_llm);

        route.post("/logout", auth::logout);
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.get("/register", auth::show_register);
    });

    route.post("/login", auth::login);
    route.post("/register", auth::register);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<laravel::http::middleware::PreventRequestForgery>();
}
