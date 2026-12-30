use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, FillValue, IntoCreate, create, factory, model};
use serde::Serialize;

use crate::models::Repository;
use crate::support::{Refusal, refused};

/// The longest variable name an environment accepts (K3).
pub const VARIABLE_NAME_MAX_CHARS: usize = 64;

/// A validated environment variable name: `^[A-Za-z_][A-Za-z0-9_]*$` and at
/// most 64 characters (K3). The constructor refuses anything else, so a key
/// is never stored under a name a shell can't use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableName(String);

impl VariableName {
    pub fn parse(raw: &str) -> Result<VariableName, Refusal> {
        let count = raw.chars().count();
        let first = raw.chars().next();
        let well_formed = matches!(first, Some(c) if c.is_ascii_alphabetic() || c == '_')
            && raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');

        if count == 0 || count > VARIABLE_NAME_MAX_CHARS || !well_formed {
            return Err(refused(format!(
                "the key name {raw:?} is not a valid variable name — it must match ^[A-Za-z_][A-Za-z0-9_]*$ and be at most {VARIABLE_NAME_MAX_CHARS} characters long"
            )));
        }

        Ok(VariableName(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What one per-key merge did to the stored blob (L1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeOutcome {
    Added,
    Rotated,
    Deleted,
    /// An empty submitted value: nothing was written, so a blank save can
    /// never wipe the existing keys.
    NoOp,
}

impl MergeOutcome {
    pub fn changed(&self) -> bool {
        !matches!(self, MergeOutcome::NoOp)
    }
}

/// The page-facing projection of one key (D4): its name, its masked/plain
/// flag and when it was last written — never its value (K1). The flag is
/// named `masked` so the page never carries the word "secret" either.
#[derive(Serialize)]
pub struct KeySummary {
    pub name: String,
    pub masked: bool,
    pub updated_at: serde_json::Value,
}

/// The page-facing projection of an environment (D4): per-key names, flags
/// and last-updated metadata plus the row timestamps, so no page prop can
/// carry a value to the browser.
#[derive(Serialize)]
pub struct EnvironmentSummary {
    pub id: u64,
    pub repository_id: u64,
    pub name: String,
    pub keys: Vec<KeySummary>,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,
}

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
    /// The decrypted blob as one JSON object — the single raw reader of the
    /// stored value. Older rows stored plain string values; both forms stay
    /// readable through it.
    fn raw_map(&self) -> serde_json::Map<String, serde_json::Value> {
        match serde_json::from_str::<serde_json::Value>(self.variables.as_ref()) {
            Ok(serde_json::Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        }
    }

    /// The variables with their explicit secret flag. Older rows stored a
    /// plain string, so their names decide whether they look secret.
    pub fn entries(&self) -> Vec<(String, String, bool)> {
        self.raw_map()
            .into_iter()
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

    /// Whether the environment already holds the named key — the duplicate
    /// check an add runs before merging.
    pub fn has_key(&self, name: &VariableName) -> bool {
        self.raw_map().contains_key(name.as_str())
    }

    /// Merges one key into the single encrypted JSON blob (D3/L1): an empty
    /// value is a no-op, otherwise only the named key is added or replaced
    /// and the blob is re-encrypted as the same single JSON object, written in
    /// the per-key object form. Runs inside the caller's locked transaction;
    /// a refusal leaves the blob untouched.
    pub async fn merge_key(&mut self, name: VariableName, value: &str, secret: bool) -> laravel::Result<MergeOutcome> {
        if value.is_empty() {
            return Ok(MergeOutcome::NoOp);
        }

        let key = name.as_str();
        let outcome = if self.has_key(&name) {
            MergeOutcome::Rotated
        } else {
            MergeOutcome::Added
        };

        let mut map = serde_json::Map::new();
        for (existing_name, existing) in self.raw_map() {
            // Every write produces the object form (K2); legacy string
            // entries become objects whose name still decides the flag.
            let entry = match existing {
                serde_json::Value::Object(object) => serde_json::Value::Object(object),
                serde_json::Value::String(value) => serde_json::json!({
                    "value": value,
                    "secret": Self::looks_secret(&existing_name),
                }),
                _ => continue,
            };
            map.insert(existing_name, entry);
        }

        let mut entry = match map.get(key) {
            Some(serde_json::Value::Object(object)) => object.clone(),
            _ => serde_json::Map::new(),
        };
        // A stored explicit flag survives a rotation that doesn't force one.
        let stored_secret = entry
            .get("secret")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or_else(|| Self::looks_secret(key));
        entry.insert("value".to_owned(), serde_json::Value::String(value.to_owned()));
        entry.insert("secret".to_owned(), serde_json::Value::Bool(secret || stored_secret));
        entry.insert("updated_at".to_owned(), serde_json::json!(laravel::now()));
        map.insert(key.to_owned(), serde_json::Value::Object(entry));

        self.reencrypt(&map).await?;

        Ok(outcome)
    }

    /// Deletes one named key from the blob (L1): every other entry stays
    /// exactly as it was. Deleting an absent key is a no-op.
    pub async fn delete_key(&mut self, name: &VariableName) -> laravel::Result<MergeOutcome> {
        let mut map = self.raw_map();

        if map.remove(name.as_str()).is_none() {
            return Ok(MergeOutcome::NoOp);
        }

        self.reencrypt(&map).await?;

        Ok(MergeOutcome::Deleted)
    }

    /// The write-only page projection (D4/K1): names, secret flags and
    /// last-updated metadata only — the values stay on the server.
    pub fn summary(&self) -> EnvironmentSummary {
        let fallback = serde_json::json!(self.updated_at);

        let keys = self
            .raw_map()
            .iter()
            .filter_map(|(name, value)| {
                let (masked, updated_at) = match value {
                    serde_json::Value::String(_) => (Self::looks_secret(name), fallback.clone()),
                    serde_json::Value::Object(object) => (
                        object
                            .get("secret")
                            .and_then(serde_json::Value::as_bool)
                            .unwrap_or_else(|| Self::looks_secret(name)),
                        object.get("updated_at").cloned().unwrap_or_else(|| fallback.clone()),
                    ),
                    _ => return None,
                };

                Some(KeySummary {
                    name: name.clone(),
                    masked,
                    updated_at,
                })
            })
            .collect();

        EnvironmentSummary {
            id: self.id,
            repository_id: self.repository_id,
            name: self.name.clone(),
            keys,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }

    /// Re-encrypts the blob as one JSON object in the per-key object form.
    async fn reencrypt(&mut self, map: &serde_json::Map<String, serde_json::Value>) -> laravel::Result<()> {
        let plain = serde_json::to_string(map).unwrap_or_else(|_| "{}".to_owned());
        self.variables = <String as FillValue<Encrypted<String>>>::fill(plain).await?;

        Ok(())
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
