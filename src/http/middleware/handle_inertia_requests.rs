use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestState, Membership, Repository, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let features = user.features().all().await?;

        let palette = palette(user.as_ref()).await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => serde_json::json!({ "user": user }),
            features => features,
            palette => palette,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// The command palette's destinations: the repositories the user works in,
/// and the open changes in them. Every page shares them, so ⌘K works
/// anywhere without a page visit first.
async fn palette(user: Option<&User>) -> laravel::Result<serde_json::Value> {
    let Some(user) = user else {
        return Ok(serde_json::json!({ "repositories": [], "change_requests": [] }));
    };

    let member_ids: Vec<u64> = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::repository_id)
        .await?;

    let repositories = Repository::query()
        .filter(Repository::user_id.eq(user.id) | Repository::id.is_in(member_ids))
        .order_by(Repository::id.desc())
        .get()
        .await?;

    let change_requests = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.is_in(repositories.iter().map(|repository| repository.id).collect::<Vec<_>>())
                & ChangeRequest::state.eq(ChangeRequestState::Open),
        )
        .order_by(ChangeRequest::id.desc())
        .limit(10)
        .with(ChangeRequest::repository)
        .get()
        .await?;

    Ok(serde_json::json!({
        "repositories": repositories
            .iter()
            .map(|repository| serde_json::json!({ "id": repository.id, "name": repository.name }))
            .collect::<Vec<_>>(),
        "change_requests": change_requests
            .iter()
            .map(|change_request| {
                // The loaded repository serializes with the model, so the
                // palette can name it without another query.
                serde_json::to_value(change_request).map(|value| {
                    serde_json::json!({
                        "id": value["id"],
                        "number": value["number"],
                        "title": value["title"],
                        "repository": value["repository"],
                    })
                })
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| laravel::Error::msg(error.to_string()))?,
    }))
}
