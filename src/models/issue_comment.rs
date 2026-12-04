use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, Issue, User};

/// One entry in a change request's or an issue's discussion.
#[model]
pub struct IssueComment {
    pub id: u64,
    pub issue_id: Option<u64>,
    pub change_request_id: Option<u64>,
    pub user_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "issue_id")]
    pub issue: BelongsTo<Option<Issue>>,
    #[belongs_to(foreign_key = "change_request_id")]
    pub change_request: BelongsTo<Option<ChangeRequest>>,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
}

#[factory(IssueComment)]
pub struct IssueCommentFactory;

impl IssueCommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<IssueComment> {
        create!(IssueComment {
            issue_id: 1,
            user_id: 1,
            body: fake.sentence(),
        })
    }
}
