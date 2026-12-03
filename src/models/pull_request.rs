use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Repository, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum PullRequestState {
    Open,
    Merged,
    Closed,
}

#[model]
pub struct PullRequest {
    pub id: u64,
    pub repository_id: u64,
    pub user_id: u64,
    pub number: i64,
    pub title: String,
    pub body: Option<String>,
    pub head_branch: String,
    pub base_branch: String,
    pub state: PullRequestState,
    pub merge_commit_sha: Option<String>,
    pub merged_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
}

#[factory(PullRequest)]
pub struct PullRequestFactory;

impl PullRequestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PullRequest> {
        create!(PullRequest {
            repository_id: 1,
            user_id: 1,
            number: 1,
            title: fake.sentence(),
            body: Some(fake.sentence()),
            head_branch: "feature".to_owned(),
            base_branch: "main".to_owned(),
            state: PullRequestState::Open,
        })
    }
}
