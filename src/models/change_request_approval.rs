use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ChangeRequest, User};

/// What a reviewer decided at one commit of the change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Approved,
    ChangesRequested,
}

/// One person's decision on a change request at one commit: evidence a
/// reviewer read the case file (an approval) or asked for work (a request for
/// changes with a note). A workflow's declared review is satisfied by an
/// agent's report or by a person's approval.
#[model]
pub struct ChangeRequestApproval {
    pub id: u64,
    pub change_request_id: u64,
    pub user_id: u64,
    /// The exact commit the reviewer read; a new tip makes it stale.
    pub sha: Option<String>,
    /// The decision recorded at that commit.
    pub decision: ReviewDecision,
    /// The note a request for changes carries.
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "change_request_id")]
    pub change_request: BelongsTo<ChangeRequest>,
    #[belongs_to(foreign_key = "user_id")]
    pub person: BelongsTo<User>,
}

#[factory(ChangeRequestApproval)]
pub struct ChangeRequestApprovalFactory;

impl ChangeRequestApprovalFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ChangeRequestApproval> {
        create!(ChangeRequestApproval {
            change_request_id: 1,
            user_id: 1,
            sha: None,
            decision: ReviewDecision::Approved,
            note: None,
        })
    }
}
