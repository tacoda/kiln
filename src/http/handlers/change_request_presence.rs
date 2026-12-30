use laravel::prelude::*;

use crate::models::{ChangeRequest, RepositoryPolicy, User, WorktreePresence};

/// How long one heartbeat keeps a viewer present. Past it the viewer is
/// expired: the list drops them instead of showing a ghost.
pub const PRESENCE_TTL_SECONDS: i64 = 30;

/// Heartbeat: records that the signed-in user is looking at this worktree
/// right now. Cheap and idempotent; a failed heartbeat on the client side
/// just means the viewer expires on its own.
pub async fn heartbeat(
    user: Authenticated<User>,
    change_request: ChangeRequest,
) -> laravel::Result<laravel::http::Json<serde_json::Value>> {
    authorize(&user, &change_request).await?;

    let now = laravel::now();

    let existing = WorktreePresence::query()
        .filter(WorktreePresence::change_request_id.eq(change_request.id))
        .filter(WorktreePresence::user_id.eq(user.id))
        .first()
        .await?;

    match existing {
        Some(mut row) => {
            laravel::model::update!(row { last_seen_at: now }).await?;
        }
        None => {
            laravel::model::create!(WorktreePresence {
                change_request_id: change_request.id,
                user_id: user.id,
                last_seen_at: now,
            })
            .await?;
        }
    }

    Ok(laravel::http::Json(serde_json::json!({
        "ok": true,
        "viewers": active_viewers(&change_request).await?,
    })))
}

/// The viewers currently present in the worktree, expired ones excluded,
/// most recent heartbeat first.
pub async fn index(
    user: Authenticated<User>,
    change_request: ChangeRequest,
) -> laravel::Result<laravel::http::Json<serde_json::Value>> {
    authorize(&user, &change_request).await?;

    Ok(laravel::http::Json(serde_json::json!({
        "viewers": active_viewers(&change_request).await?,
    })))
}

/// The active viewers as page/JSON props: id, display name, last heartbeat.
pub async fn active_viewers(change_request: &ChangeRequest) -> laravel::Result<Vec<serde_json::Value>> {
    purge_expired(change_request).await?;

    let rows = WorktreePresence::query()
        .filter(WorktreePresence::change_request_id.eq(change_request.id))
        .filter(WorktreePresence::last_seen_at.gt(cutoff()))
        .order_by(WorktreePresence::last_seen_at.desc())
        .get()
        .await?;

    let mut viewers = Vec::with_capacity(rows.len());

    for row in rows {
        let user = row.user().first_or_fail().await?;

        viewers.push(serde_json::json!({
            "id": user.id,
            "name": user.name,
            "last_seen_at": row.last_seen_at,
        }));
    }

    Ok(viewers)
}

/// Removes the expired rows of this change request, so the table does not
/// grow ghosts over time.
async fn purge_expired(change_request: &ChangeRequest) -> laravel::Result<()> {
    WorktreePresence::query()
        .filter(WorktreePresence::change_request_id.eq(change_request.id))
        .filter(WorktreePresence::last_seen_at.le(cutoff()))
        .delete()
        .await?;

    Ok(())
}

fn cutoff() -> laravel::time::Timestamp {
    laravel::now().minus(PRESENCE_TTL_SECONDS.seconds()).into()
}

async fn authorize(user: &User, change_request: &ChangeRequest) -> laravel::Result<()> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await
}
