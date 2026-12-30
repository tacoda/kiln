use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, User};

/// The last writer of one worktree file: who saved or committed it, when, and
/// at which content version. One row per (change request, path); a later
/// write replaces it.
#[model]
pub struct WorktreeFileEdit {
    pub id: u64,
    pub change_request_id: u64,
    pub path: String,
    pub writer_name: String,
    pub user_id: Option<u64>,
    pub version: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub change_request: BelongsTo<ChangeRequest>,
    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<Option<User>>,
}
