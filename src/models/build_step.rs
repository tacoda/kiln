use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::Build;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

#[model]
pub struct BuildStep {
    pub id: u64,
    pub build_id: u64,
    pub name: String,
    pub status: StepStatus,
    pub output: Option<String>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "build_id")]
    pub build: BelongsTo<Build>,
}

#[factory(BuildStep)]
pub struct BuildStepFactory;

impl BuildStepFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BuildStep> {
        create!(BuildStep {
            build_id: 1,
            name: fake.word(),
            status: StepStatus::Pending,
        })
    }
}
