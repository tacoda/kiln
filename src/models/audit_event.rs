use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// One row of the instance-level audit trail (D7): every admin action writes
/// exactly one row in the same transaction as the action. journey_events
/// stays repo-scoped (its `repository_id` is non-nullable), so instance-level
/// audit gets its own append-only table.
#[model]
pub struct AuditEvent {
    pub id: u64,
    /// The admin who performed the action.
    pub actor_id: u64,
    /// The action label, such as `admin.user.promoted` or `admin.settings.updated`.
    pub action: String,
    /// The account the action targeted, when it targeted one.
    pub target_user_id: Option<u64>,
    pub summary: String,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "actor_id")]
    pub actor: BelongsTo<User>,
    #[belongs_to(foreign_key = "target_user_id")]
    pub target_user: BelongsTo<Option<User>>,
}
