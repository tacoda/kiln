use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ChangeRequest, User};

/// One note a person left on a diff line: the file and the line on the
/// new side it anchors to, carried into the case file with the rest of
/// the discussion.
#[model]
pub struct DiffComment {
    pub id: u64,
    pub change_request_id: u64,
    pub user_id: Option<u64>,
    pub path: String,
    pub line: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub change_request: BelongsTo<ChangeRequest>,
    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<Option<User>>,
}

#[factory(DiffComment)]
pub struct DiffCommentFactory;

impl DiffCommentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<DiffComment> {
        create!(DiffComment {
            change_request_id: 1,
            user_id: 1,
            path: "src/main.rs".to_owned(),
            line: 3,
            body: "why here?".to_owned(),
        })
    }
}
