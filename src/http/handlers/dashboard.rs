use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    Build, ChangeRequest, ChangeRequestState, JourneyEvent, Membership, Notification, Repository, User,
};

/// The dashboard home: open changes across the readable repositories, the
/// repositories themselves, and the most recent unread notifications. The
/// journey log itself stays on the repository, not here.
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    // Owned repositories, plus ones the user holds a membership in.
    let member_ids: Vec<u64> = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::repository_id)
        .await?;

    let repositories = Repository::query()
        .filter(Repository::user_id.eq(user.id) | Repository::id.is_in(member_ids))
        .order_by(Repository::id.desc())
        .get()
        .await?;

    let repository_ids: Vec<u64> = repositories.iter().map(|repository| repository.id).collect();
    let repository_names: std::collections::HashMap<u64, &str> = repositories
        .iter()
        .map(|repository| (repository.id, repository.name.as_str()))
        .collect();

    // Open changes across the readable repositories, newest first.
    let open_changes = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.is_in(repository_ids.clone())
                & ChangeRequest::state.eq(ChangeRequestState::Open),
        )
        .order_by(ChangeRequest::id.desc())
        .limit(10)
        .get()
        .await?;

    let mut change_requests = Vec::new();
    for change in &open_changes {
        // The latest check state: the newest firing on the change's head
        // branch, the same query the branches tab runs.
        let latest_check = Build::query()
            .filter(Build::repository_id.eq(change.repository_id) & Build::branch.eq(&change.head_branch))
            .order_by(Build::id.desc())
            .first()
            .await?;

        change_requests.push(json!({
            "id": change.id,
            "number": change.number,
            "title": change.title,
            "head_branch": change.head_branch,
            "base_branch": change.base_branch,
            "state": change.state,
            "repository": {
                "id": change.repository_id,
                "name": repository_names[&change.repository_id],
            },
            "link": format!("/change-requests/{}", change.id),
            "latest_check": latest_check.map(|run| json!({ "id": run.id, "status": run.status })),
        }));
    }

    // Each repository with its open-change count, so the home reads as a
    // list of places with work in flight, not just a feed of events.
    let mut repository_items = Vec::new();
    for repository in &repositories {
        let open_change_count = ChangeRequest::query()
            .filter(ChangeRequest::repository_id.eq(repository.id) & ChangeRequest::state.eq(ChangeRequestState::Open))
            .count()
            .await?;

        repository_items.push(json!({
            "id": repository.id,
            "name": repository.name,
            "description": repository.description,
            "link": format!("/repositories/{}", repository.id),
            "open_change_count": open_change_count,
        }));
    }

    // The most recent unread notifications, each linked to its target when
    // the journey event behind it carries one.
    let notifications: Vec<Notification> = Notification::query()
        .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
        .order_by(Notification::id.desc())
        .limit(10)
        .get()
        .await?;

    let event_ids: Vec<u64> = notifications
        .iter()
        .map(|notification| notification.journey_event_id)
        .collect();
    let events = JourneyEvent::query()
        .filter(JourneyEvent::id.is_in(event_ids))
        .get()
        .await?;
    let events_by_id: std::collections::HashMap<u64, JourneyEvent> =
        events.into_iter().map(|event| (event.id, event)).collect();

    let mut notification_items = Vec::new();
    for notification in &notifications {
        let event = events_by_id
            .get(&notification.journey_event_id)
            .expect("a notification's journey event is in the fetched set");

        let link = event
            .change_request_id
            .map(|id| format!("/change-requests/{id}"))
            .or_else(|| event.build_id.map(|id| format!("/builds/{id}")));

        notification_items.push(json!({
            "id": notification.id,
            "read_at": notification.read_at,
            "journey_event": {
                "id": event.id,
                "kind": event.kind,
                "summary": event.summary,
                "created_at": event.created_at,
            },
            "link": link,
        }));
    }

    // The user's sample repository, if any, so the guided checklist can render
    // on the dashboard once the sample exists; null before that.
    let sample = repositories
        .iter()
        .find(|repository| Repository::is_sample(&repository.name))
        .map(|repository| {
            json!({
                "id": repository.id,
                "name": repository.name,
                "link": format!("/repositories/{}", repository.id),
            })
        })
        .unwrap_or(serde_json::Value::Null);

    Ok(inertia::render(
        "Dashboard",
        props! {
            change_requests,
            repositories => repository_items,
            // The shared notifications prop carries unread_count, so the
            // list rides under its own key.
            notification_items,
            sample_action => crate::http::handlers::sample_repository::action_prop(),
            sample,
        },
    ))
}
