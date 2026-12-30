use laravel::db::{self, AnyTransaction};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Environment, JourneyEvent, MergeOutcome, Repository, RepositoryPolicy, User, VariableName};
use crate::support::{Redactor, refused};

#[laravel::input]
#[validate(authenticated)]
pub struct NewEnvironment {
    #[validate(required, max_length(64), regex(r"\A[a-z][a-z0-9-]*\z"))]
    name: String,
    /// The variables, one KEY=value per line, merged per key into the
    /// environment's stored blob.
    #[validate(max_length(4000))]
    variables: Option<String>,
}

/// Masks a refusal's message with the repository's redactor before it is
/// returned: a refused submit that quoted a current secret value shows
/// `[redacted]` in the 409 body, never the raw value (E3/T2).
fn mask_refusal(redactor: &Redactor, refusal: crate::support::Refusal) -> crate::support::Refusal {
    refused(redactor.mask(&refusal.message))
}

/// One parsed `KEY=value` line: a validated name, its value and its secret
/// flag. The `secret:` prefix and the credential-name heuristic keep marking
/// secrets exactly as before. Every refusal is masked with `redactor`, since
/// the refused input may quote a stored secret value.
fn parse_variables(
    text: Option<&str>,
    redactor: &Redactor,
) -> Result<Vec<(VariableName, String, bool)>, crate::support::Refusal> {
    let mut entries = Vec::new();

    for line in text.unwrap_or_default().lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (forced_secret, line) = line
            .strip_prefix("secret:")
            .map(|rest| (true, rest.trim()))
            .unwrap_or((false, line));

        let Some((name, value)) = line.split_once('=') else {
            return Err(mask_refusal(
                redactor,
                crate::support::refused(format!(
                    "the variables are one KEY=value per line (prefix a line with `secret:`) — {line:?} has no '='"
                )),
            ));
        };

        let name = VariableName::parse(name.trim()).map_err(|refusal| mask_refusal(redactor, refusal))?;
        let secret = forced_secret || Environment::looks_secret(name.as_str());

        entries.push((name, value.trim().to_owned(), secret));
    }

    Ok(entries)
}

/// The per-key input of the key endpoints: a `secret:`-prefixed or plain key
/// name, validated as a variable name. A refused name is masked with
/// `redactor`, since the raw input may quote a stored secret value.
fn parse_key(raw: &str, redactor: &Redactor) -> Result<(VariableName, bool), crate::support::Refusal> {
    let (forced_secret, rest) = raw
        .strip_prefix("secret:")
        .map(|rest| (true, rest.trim()))
        .unwrap_or((false, raw.trim()));

    let name = VariableName::parse(rest).map_err(|refusal| mask_refusal(redactor, refusal))?;

    Ok((name, forced_secret))
}

/// The blob a brand-new environment starts with: one encrypted JSON object in
/// the per-key object form.
fn initial_blob(entries: &[(VariableName, String, bool)]) -> String {
    let mut map = serde_json::Map::new();

    for (name, value, secret) in entries {
        map.insert(
            name.as_str().to_owned(),
            serde_json::json!({
                "value": value,
                "secret": secret,
                "updated_at": laravel::now(),
            }),
        );
    }

    serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_owned())
}

/// Locks the environment row `FOR UPDATE` inside the caller's transaction,
/// so concurrent per-key merges serialize and no update is lost (D6).
async fn lock_environment(tx: &mut AnyTransaction<'_>, id: u64) -> laravel::Result<()> {
    db::query!(tx, "SELECT id FROM environments WHERE id = {id} FOR UPDATE")
        .statement()
        .await?;

    Ok(())
}

/// One per-key operation, applied to the environment named `environment_name`
/// inside one transaction that holds a row lock on the environment.
enum KeyOp {
    /// Adds a key; a duplicate name is refused.
    Add {
        key: VariableName,
        value: String,
        secret: bool,
    },
    /// Sets or rotates one key.
    Set {
        key: VariableName,
        value: String,
        secret: bool,
    },
    /// Deletes one key.
    Delete { key: VariableName },
}

/// Applies one per-key operation inside a locked transaction (D6/L1): the
/// merge runs on the locked row, a refusal rolls back leaving the stored blob
/// byte-identical, and only a changed blob is written. Every refusal is
/// masked with `redactor` before it is returned, since the refused input may
/// quote a stored secret value.
async fn apply_key_op(
    repository: &Repository,
    redactor: &Redactor,
    environment_name: &str,
    op: KeyOp,
) -> laravel::Result<MergeOutcome> {
    let existing = Environment::query()
        .filter(Environment::repository_id.eq(repository.id) & Environment::name.eq(environment_name))
        .first()
        .await?;

    let Some(existing) = existing else {
        return Err(mask_refusal(
            redactor,
            refused(format!(
                "environment `{environment_name}` does not exist on this repository"
            )),
        )
        .into());
    };

    let id = existing.id;
    let environment_name = environment_name.to_owned();

    db::transaction(async move |tx| {
        lock_environment(tx, id).await?;

        // The merge mutates a copy, so the update below still sees the
        // loaded row as its "before" and writes the changed blob.
        let original = Environment::find_or_fail(id).await?;
        let mut merged = original.clone();

        let outcome = match op {
            KeyOp::Add { key, value, secret } => {
                if original.has_key(&key) {
                    return Err(mask_refusal(
                        redactor,
                        refused(format!(
                            "the key `{}` already exists in environment `{environment_name}` — set or rotate it instead of adding it",
                            key.as_str()
                        )),
                    )
                    .into());
                }
                merged.merge_key(key, &value, secret).await?
            }
            KeyOp::Set { key, value, secret } => merged.merge_key(key, &value, secret).await?,
            KeyOp::Delete { key } => merged.delete_key(&key).await?,
        };

        if outcome.changed() {
            let blob = merged.variables.as_ref().to_owned();
            let mut environment = original;
            laravel::model::update!(environment { variables: blob }).await?;
        }

        Ok(outcome)
    })
    .await
}

/// Posts variables to a deploy target: a new target stores them as one
/// encrypted JSON object; an existing target merges each posted key
/// server-side, so saving can never wipe the keys that weren't posted (D3).
pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewEnvironment>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let redactor = Redactor::for_repository(&repository).await?;
    let entries = parse_variables(input.variables.as_deref(), &redactor)?;
    let count = entries.len();

    let existing = Environment::query()
        .filter(Environment::repository_id.eq(repository.id) & Environment::name.eq(&input.name))
        .first()
        .await?;

    if let Some(existing) = existing {
        let id = existing.id;

        // Each posted key that changed leaves its own key-level event; an
        // empty value is a no-op and records nothing.
        let outcomes = db::transaction(async move |tx| {
            lock_environment(tx, id).await?;

            let original = Environment::find_or_fail(id).await?;
            let mut merged = original.clone();
            let mut outcomes = Vec::new();

            for (name, value, secret) in &entries {
                let outcome = merged.merge_key(name.clone(), value, *secret).await?;
                outcomes.push((name.clone(), outcome));
            }

            if outcomes.iter().any(|(_, outcome)| outcome.changed()) {
                let blob = merged.variables.as_ref().to_owned();
                let mut environment = original;
                laravel::model::update!(environment { variables: blob }).await?;
            }

            Ok(outcomes)
        })
        .await?;

        // The history names each key that was added or rotated and the
        // environment — never a value (K5).
        for (key, outcome) in outcomes {
            let (kind, summary) = match outcome {
                MergeOutcome::Added => (
                    "environment.key.added",
                    format!(
                        "{} added key `{}` to environment `{}`",
                        user.name,
                        key.as_str(),
                        input.name
                    ),
                ),
                MergeOutcome::Rotated => (
                    "environment.key.rotated",
                    format!(
                        "{} rotated key `{}` of environment `{}`",
                        user.name,
                        key.as_str(),
                        input.name
                    ),
                ),
                _ => continue,
            };

            crate::actions::record_journey(&repository, kind, &summary, None, None, None, Some(&user)).await?;
        }
    } else {
        laravel::model::create!(Environment {
            repository: &repository,
            name: input.name.clone(),
            variables: initial_blob(&entries),
        })
        .await?;

        crate::actions::record_journey(
            &repository,
            "environment.added",
            &format!("{} added environment `{}` ({count} variables)", user.name, input.name),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

/// Adds one key to an existing deploy target (D3): a duplicate name is
/// refused with a reason and leaves the stored blob untouched.
pub async fn key_add(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<KeyChange>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let redactor = Redactor::for_repository(&repository).await?;
    let (key, forced_secret) = parse_key(&input.key, &redactor)?;
    let value = input.value.unwrap_or_default();
    let secret = forced_secret || Environment::looks_secret(key.as_str());

    let outcome = apply_key_op(
        &repository,
        &redactor,
        &input.name,
        KeyOp::Add {
            key: key.clone(),
            value,
            secret,
        },
    )
    .await?;

    if outcome.changed() {
        crate::actions::record_journey(
            &repository,
            "environment.key.added",
            &format!(
                "{} added key `{}` to environment `{}`",
                user.name,
                key.as_str(),
                input.name
            ),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

/// Sets or rotates one key of an existing deploy target (D3): only the named
/// key changes, every sibling key stays as it was.
pub async fn key_set(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<KeyChange>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let redactor = Redactor::for_repository(&repository).await?;
    let (key, forced_secret) = parse_key(&input.key, &redactor)?;
    let value = input.value.unwrap_or_default();
    let secret = forced_secret || Environment::looks_secret(key.as_str());

    let outcome = apply_key_op(
        &repository,
        &redactor,
        &input.name,
        KeyOp::Set {
            key: key.clone(),
            value,
            secret,
        },
    )
    .await?;

    if outcome.changed() {
        crate::actions::record_journey(
            &repository,
            "environment.key.rotated",
            &format!(
                "{} rotated key `{}` of environment `{}`",
                user.name,
                key.as_str(),
                input.name
            ),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

/// Deletes one key from an existing deploy target (D3): only the named key is
/// removed.
pub async fn key_delete(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<KeyRemoval>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let redactor = Redactor::for_repository(&repository).await?;
    let (key, _forced_secret) = parse_key(&input.key, &redactor)?;

    let outcome = apply_key_op(&repository, &redactor, &input.name, KeyOp::Delete { key: key.clone() }).await?;

    if matches!(outcome, MergeOutcome::Deleted) {
        crate::actions::record_journey(
            &repository,
            "environment.key.deleted",
            &format!(
                "{} deleted key `{}` from environment `{}`",
                user.name,
                key.as_str(),
                input.name
            ),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

/// The key a key-level audit summary names — the `DEPLOY_HOST` in "Taylor
/// rotated key `DEPLOY_HOST` of environment `production`". This handler writes
/// every `environment.key.*` summary in that shape, so the reader and the
/// writers share one contract (names only, never a value — K5).
fn audited_key_name(summary: &str) -> Option<&str> {
    let (_, rest) = summary.split_once("key `")?;
    let end = rest.find('`')?;
    Some(&rest[..end])
}

/// The keys an environment carried over its life: the ones still stored
/// plus the ones its key-level audit trail names, deduplicated and sorted.
async fn carried_keys(
    repository: &Repository,
    environment: Option<&Environment>,
    name: &str,
) -> laravel::Result<Vec<String>> {
    let mut keys: Vec<String> = environment
        .map(|environment| environment.entries().into_iter().map(|(name, _, _)| name).collect())
        .unwrap_or_default();

    let key_events = JourneyEvent::query()
        .filter(
            JourneyEvent::repository_id.eq(repository.id)
                & JourneyEvent::kind.starts_with("environment.key.")
                & JourneyEvent::summary.contains(format!("environment `{name}`")),
        )
        .order_by(JourneyEvent::id.asc())
        .get()
        .await?;

    for event in &key_events {
        if let Some(key) = audited_key_name(&event.summary) {
            let key = key.to_owned();
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }

    keys.sort();

    Ok(keys)
}

/// Retires a deploy target: its deployments stay on the record, and the
/// retire entry names the environment and every key it carried — names
/// and counts only, never a value (K5).
pub async fn destroy(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<EnvironmentName>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let environment = Environment::query()
        .filter(Environment::repository_id.eq(repository.id) & Environment::name.eq(&input.name))
        .first()
        .await?;

    let keys = carried_keys(&repository, environment.as_ref(), &input.name).await?;

    let summary = if keys.is_empty() {
        format!("{} retired environment `{}`", user.name, input.name)
    } else {
        format!(
            "{} retired environment `{}` ({} keys: {})",
            user.name,
            input.name,
            keys.len(),
            keys.join(", ")
        )
    };

    if let Some(environment) = environment {
        environment.delete().await?;
    }

    crate::actions::record_journey(
        &repository,
        "environment.retired",
        &summary,
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

#[laravel::input]
#[validate(authenticated)]
pub struct EnvironmentName {
    #[validate(required, max_length(64))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct KeyChange {
    #[validate(required, max_length(64))]
    name: String,
    #[validate(required)]
    key: String,
    #[validate(max_length(4000))]
    value: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct KeyRemoval {
    #[validate(required, max_length(64))]
    name: String,
    #[validate(required)]
    key: String,
}
