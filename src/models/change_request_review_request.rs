use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, User};

/// One named reviewer's request to review a change request: the change was
/// sent to them at a tip. A new tip makes the request stale; re-requesting
/// the same reviewer refreshes the row in place.
#[model]
pub struct ChangeRequestReviewRequest {
    pub id: u64,
    pub change_request_id: u64,
    pub reviewer_id: u64,
    pub requested_by_id: u64,
    /// The tip at request time; a new tip makes the request stale.
    pub sha: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "change_request_id")]
    pub change_request: BelongsTo<ChangeRequest>,
    #[belongs_to(foreign_key = "reviewer_id")]
    pub reviewer: BelongsTo<User>,
    #[belongs_to(foreign_key = "requested_by_id")]
    pub requested_by: BelongsTo<User>,
}

#[factory(ChangeRequestReviewRequest)]
pub struct ChangeRequestReviewRequestFactory;

impl ChangeRequestReviewRequestFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ChangeRequestReviewRequest> {
        create!(ChangeRequestReviewRequest {
            change_request_id: 1,
            reviewer_id: 1,
            requested_by_id: 1,
            sha: None,
        })
    }
}
