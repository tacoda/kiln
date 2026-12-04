use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestState, Notification, Repository, User};

/// The dashboard home: repositories, open change requests, notifications.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let repositories = Repository::query()
        .filter(Repository::user_id.eq(user.id))
        .order_by(Repository::id.desc())
        .get()
        .await?;

    let change_requests = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id
                .is_in(repositories.iter().map(|repository| repository.id).collect::<Vec<_>>())
                & ChangeRequest::state.eq(ChangeRequestState::Open),
        )
        .order_by(ChangeRequest::id.desc())
        .limit(10)
        .with(ChangeRequest::repository)
        .get()
        .await?;

    let notifications: Vec<Notification> = Notification::query()
        .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
        .order_by(Notification::id.desc())
        .limit(10)
        .with(Notification::journey_event)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            repositories,
            change_requests,
            notifications,
        },
    ))
}
