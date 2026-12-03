use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::{Issue, User};

#[model]
pub struct IssueComment {
    pub id: u64,
    pub issue_id: u64,
    pub user_id: u64,
    pub body: String,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to]
    pub issue: BelongsTo<Issue>,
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
