use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{AgentRun, Build, ChangeRequest, Repository, User};

/// One entry in a change's journey log: an append-only record of what
/// happened to the work — firings, agent runs, discussion, landings.
#[model]
pub struct JourneyEvent {
    pub id: u64,
    pub repository_id: u64,
    pub change_request_id: Option<u64>,
    pub build_id: Option<u64>,
    pub agent_run_id: Option<u64>,
    pub user_id: Option<u64>,
    pub kind: String,
    pub summary: String,
    pub created_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to(foreign_key = "change_request_id")]
    pub change_request: BelongsTo<Option<ChangeRequest>>,
    #[belongs_to(foreign_key = "build_id")]
    pub build: BelongsTo<Option<Build>>,
    #[belongs_to(foreign_key = "agent_run_id")]
    pub agent_run: BelongsTo<Option<AgentRun>>,
    #[belongs_to(foreign_key = "user_id")]
    pub actor: BelongsTo<Option<User>>,
}

#[factory(JourneyEvent)]
pub struct JourneyEventFactory;

impl JourneyEventFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<JourneyEvent> {
        create!(JourneyEvent {
            repository_id: 1,
            kind: "note".to_owned(),
            summary: "something happened".to_owned(),
        })
    }
}
