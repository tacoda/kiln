use laravel::prelude::*;
use serde_json::json;

use crate::models::{Build, Membership, Repository, RepositoryPolicy, User};
use crate::support;

/// The JSON API authenticates with a bearer token: a user's git access
/// token, whose hash the Settings page minted. The token rides the
/// `Authorization` header and never enters a URL.
async fn api_user(request: &Request) -> laravel::Result<User> {
    let Some(header) = request.header("authorization") else {
        laravel::abort!(401, "send an `Authorization: Bearer <token>` header");
    };

    let Some(user) = support::authenticate_api_token(header).await? else {
        laravel::abort!(401, "that token doesn't belong to anyone");
    };

    Ok(user)
}

/// The repositories the token holder works in: owned plus memberships.
pub async fn repositories(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let user = api_user(&request).await?;

    let member_ids: Vec<u64> = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::repository_id)
        .await?;

    let repositories = Repository::query()
        .filter(Repository::user_id.eq(user.id) | Repository::id.is_in(member_ids))
        .order_by(Repository::id.desc())
        .get()
        .await?;

    Ok(Json(json!({
        "repositories": repositories
            .iter()
            .map(|repository| json!({
                "id": repository.id,
                "name": repository.name,
                "description": repository.description,
            }))
            .collect::<Vec<_>>(),
    })))
}

/// One firing, with its steps.
pub async fn build(build: Build, request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let user = api_user(&request).await?;

    let repository = build.repository().first_or_fail().await?;
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let steps = build.steps().get().await?;

    Ok(Json(json!({
        "build": {
            "id": build.id,
            "branch": build.branch,
            "sha": build.sha,
            "status": build.status,
            "steps": steps
                .iter()
                .map(|step| json!({ "name": step.name, "status": step.status }))
                .collect::<Vec<_>>(),
        }
    })))
}
