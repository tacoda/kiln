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
    /// The variables with their explicit secret flag. Older rows stored a
    /// plain string, so their names decide whether they look secret.
    pub fn entries(&self) -> Vec<(String, String, bool)> {
        let Ok(map) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&self.variables) else {
            return Vec::new();
        };

        map.into_iter()
            .filter_map(|(name, value)| match value {
                serde_json::Value::String(value) => Some((name.clone(), value, Self::looks_secret(&name))),
                serde_json::Value::Object(object) => {
                    let value = object.get("value")?.as_str()?.to_owned();
                    let secret = object
                        .get("secret")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or_else(|| Self::looks_secret(&name));

                    Some((name, value, secret))
                }
                _ => None,
            })
            .collect()
    }

    /// The variables as plain `(name, value)` pairs, decrypted for a job's
    /// own process environment.
    pub fn plain(&self) -> Vec<(String, String)> {
        self.entries()
            .into_iter()
            .map(|(name, value, _)| (name, value))
            .collect()
    }

    /// The values to mask in logs.
    pub fn secrets(&self) -> Vec<String> {
        self.entries()
            .into_iter()
            .filter(|(_, _, secret)| *secret)
            .map(|(_, value, _)| value)
            .collect()
    }

    /// The fallback for older rows and names added without a flag.
    pub fn looks_secret(name: &str) -> bool {
        let name = name.to_ascii_uppercase();

        ["TOKEN", "SECRET", "PASSWORD", "PASS", "KEY", "CREDENTIAL", "AUTH"]
            .iter()
            .any(|needle| name.contains(needle))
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
