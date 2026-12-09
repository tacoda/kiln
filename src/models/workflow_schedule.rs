use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Repository;

/// The firing memory of one scheduled workflow file: the cron lives in the
/// file, this row remembers when the file's schedule last fired, so the
/// scheduler fires it once per due tick and catches up after a rest.
#[model]
pub struct WorkflowSchedule {
    pub id: u64,
    pub repository_id: u64,
    pub path: String,
    pub last_fired_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

#[factory(WorkflowSchedule)]
pub struct WorkflowScheduleFactory;

impl WorkflowScheduleFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<WorkflowSchedule> {
        create!(WorkflowSchedule {
            repository_id: 1,
            path: ".kiln/workflows/nightly.toml".to_owned(),
            last_fired_at: None,
        })
    }
}
