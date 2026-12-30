use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AgentSessionLine, Build, ChangeRequest, Repository, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum AgentStatus {
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

#[model]
pub struct AgentRun {
    pub id: u64,
    pub user_id: u64,
    pub repository_id: u64,
    pub build_id: Option<u64>,
    pub change_request_id: Option<u64>,
    pub provider: String,
    pub model: String,
    pub prompt: String,
    pub status: AgentStatus,
    /// Whether the session's work files as a change request when it ends.
    pub file: bool,
    /// The tokens the session spent, summed over every exchange.
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub result: Option<String>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub build: BelongsTo<Option<Build>>,
    #[belongs_to(foreign_key = "change_request_id")]
    pub change_request: BelongsTo<Option<ChangeRequest>>,
    #[has_many]
    pub session_lines: HasMany<AgentSessionLine>,
}

#[factory(AgentRun)]
pub struct AgentRunFactory;

impl AgentRunFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AgentRun> {
        create!(AgentRun {
            user_id: 1,
            repository_id: 1,
            provider: "anthropic".to_owned(),
            model: "claude-sonnet-4-5".to_owned(),
            prompt: fake.sentence(),
            status: AgentStatus::Running,
            file: false,
            input_tokens: 0,
            output_tokens: 0,
        })
    }
}
