use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::{Build, Repository, User};

/// What is live where: one passing deploy against a named environment,
/// with the commit, the firing, and the person whose approval put it
/// there.
#[model]
pub struct Deployment {
    pub id: u64,
    pub repository_id: u64,
    pub build_id: u64,
    pub user_id: Option<u64>,
    pub environment: String,
    pub sha: String,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub build: BelongsTo<Build>,
    #[belongs_to(foreign_key = "user_id")]
    pub approver: BelongsTo<Option<User>>,
}

#[factory(Deployment)]
pub struct DeploymentFactory;

impl DeploymentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Deployment> {
        create!(Deployment {
            repository_id: 1,
            build_id: 1,
            environment: "production".to_owned(),
            sha: "abc123def456".to_owned(),
        })
    }
}
