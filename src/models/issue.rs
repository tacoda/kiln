use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use serde::{Deserialize, Serialize};

use crate::models::{ChangeRequest, IssueComment, Repository, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum IssueState {
    Open,
    Closed,
}

#[model]
pub struct Issue {
    pub id: u64,
    pub repository_id: u64,
    pub user_id: u64,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub state: IssueState,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[has_many]
    pub comments: HasMany<IssueComment>,
    #[has_many(foreign_key = "issue_id")]
    pub change_requests: HasMany<ChangeRequest>,
}

#[factory(Issue)]
pub struct IssueFactory;

impl IssueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Issue> {
        create!(Issue {
            repository_id: 1,
            user_id: 1,
            number: 1,
            title: fake.sentence(),
            body: Some(fake.sentence()),
            state: IssueState::Open,
        })
    }
}
