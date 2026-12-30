use laravel::prelude::*;

use crate::actions;
use crate::models::User;

/// The one-click sample action as a page prop: the visible label, the POST
/// method and the public route. Every first-run surface (the command palette
/// and the empty states) offers exactly this, so the label and route have one
/// owner here instead of being re-typed per page.
pub fn action_prop() -> serde_json::Value {
    serde_json::json!({
        "label": "Try a sample repository",
        "method": "post",
        "href": "/sample-repository",
    })
}

/// One click on "Try a sample repository": creates or reuses the user's
/// sample repository, starts a passing run on it when it has none, and lands
/// the user on the run page. A seeding failure or an archived sample refuses
/// inline (409) with a person-actionable reason.
pub async fn store(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let (repository, build) = actions::create_sample(&user).await?;

    match build {
        // A form post answers 303 See Other, so the browser follows with a
        // GET of the run page.
        Some(build) => Ok(redirect!(crate::http::handlers::builds::show, build.id).status(303)),
        None => Ok(redirect!(crate::http::handlers::repositories::show, &repository).status(303)),
    }
}
