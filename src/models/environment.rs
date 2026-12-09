use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};

use crate::models::Repository;

/// A deploy target: the variables its deploy job's steps receive as
/// `ENV_*`, stored encrypted as one value, so secrets never enter the
/// workflow file.
#[model]
pub struct Environment {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    /// The variables, one encrypted JSON object; the value stays on the
    /// server — serialization skips it.
    #[serde(skip)]
    pub variables: Encrypted<String>,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

impl Environment {
    /// The variables as plain `(name, value)` pairs, decrypted for the
    /// deploy's own process environment.
    pub fn plain(&self) -> Vec<(String, String)> {
        let Ok(map) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&self.variables) else {
            return Vec::new();
        };

        map.into_iter()
            .filter_map(|(name, value)| value.as_str().map(|value| (name, value.to_owned())))
            .collect()
    }
}

#[factory(Environment)]
pub struct EnvironmentFactory;

impl EnvironmentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Environment> {
        create!(Environment {
            repository_id: 1,
            name: "production".to_owned(),
            variables: r#"{"DEPLOY_HOST":"target.example"}"#.to_owned(),
        })
    }
}
