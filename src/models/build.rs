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
    Cancelled,
}

#[model]
pub struct Build {
    pub id: u64,
    pub repository_id: u64,
    pub branch: String,
    pub sha: String,
    pub status: BuildStatus,
    /// Why the firing started: a push, a change request, a schedule, or a
    /// person's hand on a manual run.
    pub trigger: String,
    /// The workflow file this run belongs to; empty for legacy command runs
    /// and configuration checks.
    pub workflow_path: Option<String>,
    pub workflow_name: Option<String>,
    /// Runs sharing a non-empty group in one repository run one at a time.
    pub concurrency_group: Option<String>,
    /// The values a manual run carried, for the run's record.
    pub inputs: Option<laravel::db::Json<serde_json::Value>>,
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
            trigger: "push".to_owned(),
            workflow_path: None,
            workflow_name: None,
            concurrency_group: None,
            inputs: None,
        })
    }
}
