use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{JourneyEvent, User};

/// One thing that happened to a change the user is party to, sourced from
/// the journey event log — nothing is tracked twice.
#[model]
pub struct Notification {
    pub id: u64,
    pub user_id: u64,
    pub journey_event_id: u64,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub journey_event: BelongsTo<JourneyEvent>,
}
