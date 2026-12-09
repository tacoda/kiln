use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, User};

/// One command a person ran in a change request's worktree from the
/// browser: the command, its captured output, and how it ended.
#[model]
pub struct ConsoleRun {
    pub id: u64,
    pub change_request_id: u64,
    pub user_id: Option<u64>,
    pub command: String,
    pub output: Option<String>,
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub change_request: BelongsTo<ChangeRequest>,
    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<Option<User>>,
}

#[factory(ConsoleRun)]
pub struct ConsoleRunFactory;

impl ConsoleRunFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ConsoleRun> {
        create!(ConsoleRun {
            change_request_id: 1,
            user_id: 1,
            command: "cargo test".to_owned(),
            status: "running".to_owned(),
        })
    }
}
