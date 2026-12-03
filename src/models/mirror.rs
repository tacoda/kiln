use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Repository;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Forge {
    Github,
    Gitlab,
}

#[model]
pub struct Mirror {
    pub id: u64,
    pub repository_id: u64,
    pub forge: Forge,
    pub remote: String,
    #[serde(skip)]
    pub token: Encrypted<String>,
    pub enabled: bool,
    pub last_synced_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

#[factory(Mirror)]
pub struct MirrorFactory;

impl MirrorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Mirror> {
        create!(Mirror {
            repository_id: 1,
            forge: Forge::Github,
            remote: format!("github.com/{forge}", forge = fake.word()),
            token: "mirror-token".to_owned(),
            enabled: true,
        })
    }
}
