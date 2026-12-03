use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::AgentRun;

#[model]
pub struct AgentSessionLine {
    pub id: u64,
    pub agent_run_id: u64,
    pub sequence: i64,
    pub role: String,
    pub content: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub agent_run: BelongsTo<AgentRun>,
}

#[factory(AgentSessionLine)]
pub struct AgentSessionLineFactory;

impl AgentSessionLineFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AgentSessionLine> {
        create!(AgentSessionLine {
            agent_run_id: 1,
            sequence: 1,
            role: "assistant".to_owned(),
            content: fake.sentence(),
        })
    }
}
