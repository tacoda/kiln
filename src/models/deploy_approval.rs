use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Build, User};

/// A production deploy gate: the pipeline waits until a person with the
/// write role approves or rejects the job, and the decision is recorded here.
#[model]
pub struct DeployApproval {
    pub id: u64,
    pub build_id: u64,
    pub job: String,
    /// The membership role the gate expects from its decider; null means
    /// the deploy gate's write rule.
    pub role: Option<String>,
    pub user_id: Option<u64>,
    pub decision: String,
    pub decided_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "build_id")]
    pub build: BelongsTo<Build>,
    #[belongs_to(foreign_key = "user_id")]
    pub approver: BelongsTo<Option<User>>,
}

#[factory(DeployApproval)]
pub struct DeployApprovalFactory;

impl DeployApprovalFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<DeployApproval> {
        create!(DeployApproval {
            build_id: 1,
            job: "deploy".to_owned(),
            role: None,
            decision: "pending".to_owned(),
        })
    }
}
