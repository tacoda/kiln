use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::mark_read;
use crate::models::{Notification, User};

/// The notifications list; viewing it marks everything read.
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let notifications: Vec<Notification> = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .order_by(Notification::id.desc())
        .limit(50)
        .with(Notification::journey_event)
        .get()
        .await?;

    // The shared notifications prop carries unread_count, so the list
    // rides under its own key.
    Ok(inertia::render(
        "Notifications/Index",
        props! { notification_items => notifications },
    ))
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
