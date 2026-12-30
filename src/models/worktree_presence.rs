use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, User};

/// One viewer's presence in a change request's worktree: the time of their
/// last heartbeat. A viewer whose last heartbeat is older than the TTL is
/// expired and never shown as a ghost.
#[model]
pub struct WorktreePresence {
    pub id: u64,
    pub change_request_id: u64,
    pub user_id: u64,
    pub last_seen_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub change_request: BelongsTo<ChangeRequest>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
