use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{Build, ChangeRequest, ChangeRequestState, Membership, Notification, Repository, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let features = user.features().all().await?;

        let palette = palette(user.as_ref()).await?;

        // One COUNT query per request: the shell's unread badge reads this
        // shared prop, and re-deriving it here keeps it from ever drifting
        // away from the rows' read_at. Guests share zero.
        let unread_count = match user.as_ref() {
            Some(user) => {
                Notification::query()
                    .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
                    .count()
                    .await?
            }
            None => 0,
        };

        // The shell's admin link (T4): only an instance admin gets it, and it
        // rides the shared props so every page can render the nav link. The
        // layout still keys off auth.user.is_admin; this is the link itself.
        let admin_link: Option<&'static str> = user.as_ref().filter(|user| user.is_admin).map(|_| "/admin");

        // The input a failed submission flashed, so a page the user is sent
        // back to can restore what they had entered.
        let old = request.session()?.get::<serde_json::Value>("_old_input");

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => serde_json::json!({ "user": user }),
            admin_link,
            features => features,
            palette => palette,
            old => old,
            notifications => serde_json::json!({ "unread_count": unread_count }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// The command palette's destinations: the repositories the user works in,
/// and the open changes in them. Every page shares them, so ⌘K works
/// anywhere without a page visit first. Each repository also carries its
/// code and history hrefs, so the palette reaches them from any page.
async fn palette(user: Option<&User>) -> laravel::Result<serde_json::Value> {
    let Some(user) = user else {
        return Ok(serde_json::json!({
            "repositories": [],
            "change_requests": [],
            "runs": [],
            "sample_action": crate::http::handlers::sample_repository::action_prop(),
        }));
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

    // The latest runs across those repositories: the palette reaches a
    // firing the way it reaches a change.
    let repository_ids: Vec<u64> = repositories.iter().map(|repository| repository.id).collect();

    let runs: Vec<Build> = if repository_ids.is_empty() {
        Vec::new()
    } else {
        Build::query()
            .filter(Build::repository_id.is_in(repository_ids.clone()))
            .order_by(Build::id.desc())
            .limit(10)
            .with(Build::repository)
            .get()
            .await?
    };

    Ok(serde_json::json!({
        "repositories": repositories
            .iter()
            .map(|repository| {
                serde_json::json!({
                    "id": repository.id,
                    "name": repository.name,
                    "code": format!("/repositories/{}/code", repository.id),
                    "history": format!("/repositories/{}/history", repository.id),
                })
            })
            .collect::<Vec<_>>(),
        "runs": runs
            .iter()
            .map(|run| serde_json::json!({
                "id": run.id,
                "branch": run.branch,
                "status": run.status,
                "trigger": run.trigger,
                "repository": { "id": run.repository_id, "name": run.repository.name },
            }))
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
        // The sample action rides the palette everywhere: it POSTs, it never
        // navigates, so the palette gains an action destination, not a page.
        "sample_action": crate::http::handlers::sample_repository::action_prop(),
    }))
}
