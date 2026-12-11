use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Build, Repository};

/// The active run in one repository's concurrency group.
#[model]
pub struct ConcurrencyLock {
    pub id: u64,
    pub repository_id: u64,
    pub group: String,
    pub build_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
    #[belongs_to]
    pub build: BelongsTo<Build>,
}
