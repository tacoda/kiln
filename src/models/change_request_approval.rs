use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, User};

/// One person's approval of a change request: evidence a reviewer read the
/// case file. A workflow's declared review is satisfied by an agent's
/// report or by a person's approval.
#[model]
pub struct ChangeRequestApproval {
    pub id: u64,
    pub change_request_id: u64,
    pub user_id: u64,
    /// The exact commit the approver read; a new tip makes it stale.
    pub sha: Option<String>,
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
        })
    }
}
