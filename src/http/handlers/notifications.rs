use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::mark_read;
use crate::models::{Notification, User};

/// Notifications per page on the list; the page rides in the URL.
const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct NotificationsQuery {
    page: Option<u64>,
}

/// The notifications list, 25 per page, newest first. Read semantics:
/// viewing the list marks nothing — a notification becomes read when it is
/// opened (its read action) or when "mark all read" is pressed explicitly.
pub async fn index(user: Authenticated<User>, query: Query<NotificationsQuery>) -> laravel::Result<Page> {
    let _ = &query;

    let notifications = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .order_by(Notification::id.desc())
        .with(Notification::journey_event)
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|notification| {
            let event: &crate::models::JourneyEvent = &notification.journey_event;

            json!({
                "id": notification.id,
                "read_at": notification.read_at,
                "link": event.link(),
                "journey_event": {
                    "id": event.id,
                    "kind": event.kind,
                    "summary": event.summary,
                    "created_at": event.created_at,
                },
            })
        });

    // The shared notifications prop carries unread_count, so the list
    // rides under its own key.
    Ok(inertia::render(
        "Notifications/Index",
        props! { notification_items => notifications },
    ))
}

/// Marks one notification read and opens its target. The `next` field may
/// name a local path to open after reading; anything else falls back to the
/// list.
pub async fn read(
    user: Authenticated<User>,
    notification: Notification,
    Valid(input): Valid<ReadNotification>,
) -> laravel::Result<Redirect> {
    if notification.user_id != user.id {
        laravel::abort!(403, "that notification is not yours");
    }

    let mut notification = notification;
    mark_read(&mut notification).await?;

    let next = input
        .next
        .filter(|next| next.starts_with('/') && !next.starts_with("//"));

    Ok(match next {
        Some(next) => Redirect::to(&next),
        None => redirect!(crate::http::handlers::notifications::index, ()),
    })
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReadNotification {
    next: Option<String>,
}

pub async fn read_all(user: Authenticated<User>) -> laravel::Result<Redirect> {
    let unread: Vec<Notification> = Notification::query()
        .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
        .get()
        .await?;

    for mut notification in unread {
        mark_read(&mut notification).await?;
    }

    Ok(redirect!(crate::http::handlers::notifications::index, ()))
}
