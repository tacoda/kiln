use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestState, JourneyEvent, Membership, Notification, Repository, User};

/// The dashboard home: repositories, open change requests, notifications,
/// and the journey feed.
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

    let notifications: Vec<Notification> = Notification::query()
        .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
        .order_by(Notification::id.desc())
        .limit(10)
        .with(Notification::journey_event)
        .get()
        .await?;

    let journey: Vec<JourneyEvent> = JourneyEvent::query()
        .filter(
            JourneyEvent::repository_id.is_in(repositories.iter().map(|repository| repository.id).collect::<Vec<_>>()),
        )
        .order_by(JourneyEvent::id.desc())
        .limit(20)
        .with(JourneyEvent::repository)
        .with(JourneyEvent::actor)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            repositories,
            change_requests,
            notifications,
            journey,
        },
    ))
}
