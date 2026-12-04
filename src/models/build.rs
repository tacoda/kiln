use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::workflow::RunId;
use serde::{Deserialize, Serialize};

use crate::models::{BuildStep, DeployApproval, Repository, RepositoryPolicy, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum BuildStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
}

#[model]
pub struct Build {
    pub id: u64,
    pub repository_id: u64,
    pub branch: String,
    pub sha: String,
    pub status: BuildStatus,
    pub run_id: Option<RunId>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[has_many]
    pub steps: HasMany<BuildStep>,
    #[has_many(foreign_key = "build_id")]
    pub deploy_approvals: HasMany<DeployApproval>,
}

pub struct BuildPolicy;

#[policy]
impl BuildPolicy {
    pub async fn view(user: &User, build: &Build) -> laravel::Result<bool> {
        let repository = build.repository().first_or_fail().await?;

        RepositoryPolicy::view(user, &repository).await
    }
}

#[factory(Build)]
pub struct BuildFactory;

impl BuildFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Build> {
        create!(Build {
            repository_id: 1,
            branch: "main".to_owned(),
            sha: fake.word(),
            status: BuildStatus::Queued,
        })
    }
}
