use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AgentRun, Issue, Repository, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChangeRequestState {
    Open,
    Merged,
    Closed,
}

#[model]
pub struct ChangeRequest {
    pub id: u64,
    pub repository_id: u64,
    pub issue_id: Option<u64>,
    pub user_id: u64,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub head_branch: String,
    pub base_branch: String,
    pub state: ChangeRequestState,
    pub merge_commit_sha: Option<String>,
    pub merged_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to(foreign_key = "issue_id")]
    pub issue: BelongsTo<Option<Issue>>,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    #[has_many(foreign_key = "change_request_id")]
    pub agent_runs: HasMany<AgentRun>,
}

#[factory(ChangeRequest)]
pub struct ChangeRequestFactory;

impl ChangeRequestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ChangeRequest> {
        create!(ChangeRequest {
            repository_id: 1,
            user_id: 1,
            number: 1,
            title: fake.sentence(),
            body: Some(fake.sentence()),
            head_branch: "feature".to_owned(),
            base_branch: "main".to_owned(),
            state: ChangeRequestState::Open,
        })
    }
}
