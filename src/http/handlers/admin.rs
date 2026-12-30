use laravel::db::{self, AnyTransaction};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, ValidRequest};
use serde::Serialize;

use crate::models::{AuditEvent, InstanceSetting, Invite, Repository, User, UserPolicy};

/// One invite as the admin page lists it: its derived state label (F296) and,
/// for a used invite, the account it created.
#[derive(Serialize)]
pub struct InviteRow {
    pub id: u64,
    pub email: Option<String>,
    pub status: &'static str,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub used_by_email: Option<String>,
}

/// One account as the admin page lists it (O21): who it is, whether it is an
/// instance admin, and whether it is disabled.
#[derive(Serialize)]
pub struct UserRow {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub state: &'static str,
    pub created_at: Timestamp,
}

/// One repository as the admin page lists it: its name, its owner, when it was
/// created.
#[derive(Serialize)]
pub struct RepositoryRow {
    pub id: u64,
    pub name: String,
    pub owner_email: String,
    pub created_at: Timestamp,
}

/// One audit-trail entry as the admin page lists it.
#[derive(Serialize)]
pub struct AuditRow {
    pub id: u64,
    pub action: String,
    pub actor_email: String,
    pub target_email: Option<String>,
    pub summary: String,
    pub created_at: Timestamp,
}

/// The instance admin page: the users, repositories, invites, the instance
/// registration settings, and the audit trail, plus the one-shot flashes from
/// the action responses (D3: authorized here, never by hiding the page).
pub async fn show(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    user.authorize(UserPolicy::admin, ()).await?;

    // The plain link and the temporary password are flashed once, on the
    // responses that created them; the database only holds their hashes.
    let invite_link: Option<String> = request.session()?.pull("invite_link");
    let temp_password: Option<String> = request.session()?.pull("temp_password");

    let accounts = User::query().order_by(User::id.asc()).get().await?;

    let user_rows = accounts
        .iter()
        .map(|account| UserRow {
            id: account.id,
            name: account.name.clone(),
            email: account.email.clone(),
            is_admin: account.is_admin,
            state: if account.disabled_at.is_some() {
                "disabled"
            } else {
                "active"
            },
            created_at: account.created_at,
        })
        .collect::<Vec<_>>();

    let repositories = Repository::query()
        .order_by(Repository::id.asc())
        .with(Repository::user)
        .get()
        .await?;

    let repository_rows = repositories
        .iter()
        .map(|repository| RepositoryRow {
            id: repository.id,
            name: repository.name.clone(),
            owner_email: repository.user.email.clone(),
            created_at: repository.created_at,
        })
        .collect::<Vec<_>>();

    let invites = Invite::query().order_by(Invite::id.desc()).get().await?;

    let used_by_ids: Vec<u64> = invites.iter().filter_map(|invite| invite.used_by).collect();

    let mut emails = std::collections::HashMap::new();

    if !used_by_ids.is_empty() {
        for account in User::query().filter(User::id.is_in(used_by_ids)).get().await? {
            emails.insert(account.id, account.email);
        }
    }

    let invite_rows = invites
        .into_iter()
        .map(|invite| {
            let status = invite.status().label();
            let used_by = invite.used_by;
            let used_at = invite.used_at;
            InviteRow {
                id: invite.id,
                email: invite.email,
                status,
                expires_at: invite.expires_at,
                created_at: invite.created_at,
                used_at,
                used_by_email: used_by.and_then(|id| emails.get(&id).cloned()),
            }
        })
        .collect::<Vec<_>>();

    let events = AuditEvent::query()
        .order_by(AuditEvent::id.desc())
        .limit(50)
        .get()
        .await?;

    let mut people = emails;

    let mut person_ids: Vec<u64> = events.iter().map(|event| event.actor_id).collect();
    person_ids.extend(events.iter().filter_map(|event| event.target_user_id));

    if !person_ids.is_empty() {
        for account in User::query().filter(User::id.is_in(person_ids)).get().await? {
            people.insert(account.id, account.email);
        }
    }

    let audit_rows = events
        .into_iter()
        .map(|event| AuditRow {
            id: event.id,
            action: event.action,
            actor_email: people.get(&event.actor_id).cloned().unwrap_or_default(),
            target_email: event.target_user_id.and_then(|id| people.get(&id).cloned()),
            summary: event.summary,
            created_at: event.created_at,
        })
        .collect::<Vec<_>>();

    let settings = InstanceSetting::current().await?;

    Ok(inertia::render(
        "Admin",
        props! {
            invite_link,
            temp_password,
            users => user_rows,
            repositories => repository_rows,
            invites => invite_rows,
            audit_events => audit_rows,
            registration_mode => settings.registration_mode,
            allowed_domains => settings.allowed_domains.0,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvite {
    /// The email the invite is bound to; empty means anyone may use it.
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(required, min_value(1))]
    expires_in_hours: u64,
}

/// Creates a single-use expiring invite (D6): the full link is flashed to the
/// admin exactly once, only the token's hash is stored, and the creation is
/// audited in the same transaction (D7/T2).
pub async fn store(user: Authenticated<User>, input: ValidRequest<NewInvite>) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let email = input
        .email
        .as_ref()
        .map(|email| email.trim().to_lowercase())
        .filter(|email| !email.is_empty());

    let token = db::transaction(async |tx| {
        let (token, invite) = Invite::issue(email, input.expires_in_hours, user.id).await?;

        audit(
            tx,
            user.id,
            "admin.invite.created",
            None,
            &format!(
                "created invite #{} for {}",
                invite.id,
                invite.email.as_deref().unwrap_or("anyone")
            ),
        )
        .await?;

        Ok(token)
    })
    .await?;

    input
        .request()
        .session()?
        .flash("invite_link", Invite::link_for(&token));

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// Revokes an invite so it no longer authorizes registration; the revocation
/// is audited in the same transaction (D7/T2).
pub async fn revoke(user: Authenticated<User>, invite: Invite) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    db::transaction(async |tx| {
        invite.revoke(tx).await?;

        audit(
            tx,
            user.id,
            "admin.invite.revoked",
            None,
            &format!("revoked invite #{}", invite.id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// Promotes an account to instance admin; audited in the same transaction
/// (L2/T2/K6/K7).
pub async fn promote(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let target_id = target.id;

    db::transaction(async |tx| {
        let mut target = User::find_or_fail(target_id).await?;

        if !target.is_admin {
            update!(target { is_admin: true }).await?;
        }

        audit(
            tx,
            user.id,
            "admin.user.promoted",
            Some(target_id),
            &format!("promoted {} to instance admin", target.email),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// Demotes an instance admin (L2). The last-admin guard (D9) runs in a
/// transaction that first locks the admin rows `FOR UPDATE`, so racing
/// demotes serialize and the instance is never left without an admin: demoting
/// the sole remaining admin is refused.
pub async fn demote(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let target_id = target.id;

    let allowed = db::transaction(async |tx| {
        let (target_is_admin, allowed) = admin_guard(tx, target_id).await?;

        if !target_is_admin || !allowed {
            return Ok(allowed);
        }

        let mut target = User::find_or_fail(target_id).await?;

        update!(target { is_admin: false }).await?;

        audit(
            tx,
            user.id,
            "admin.user.demoted",
            Some(target_id),
            &format!("demoted {} from instance admin", target.email),
        )
        .await?;

        Ok(true)
    })
    .await?;

    if allowed {
        Ok(redirect!(crate::http::handlers::admin::show))
    } else {
        Ok(
            Redirect::back()
                .with_errors(InvalidInput::new().with("admin", "the last instance admin cannot be demoted")),
        )
    }
}

/// Disables an account (L5): it can no longer log in, use tokens, or keep a
/// session. The session rows are deleted (best effort) and the
/// EnsureActiveAccount middleware is the authoritative check. Disabling the
/// sole remaining admin is refused by the same locked guard as demote (D9).
pub async fn disable(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let target_id = target.id;

    let allowed = db::transaction(async |tx| {
        let (target_is_admin, allowed) = admin_guard(tx, target_id).await?;

        if target_is_admin && !allowed {
            return Ok(false);
        }

        let email = User::find_or_fail(target_id).await?.email;

        db::query!(
            tx,
            "UPDATE users SET disabled_at = NOW(), updated_at = NOW() WHERE id = {target_id}"
        )
        .statement()
        .await?;

        // Best effort: drop the account's stored session rows; the
        // middleware invalidates whatever remains on its next request.
        db::query!(tx, "DELETE FROM sessions WHERE user_id = {target_id}")
            .statement()
            .await?;

        audit(
            tx,
            user.id,
            "admin.user.disabled",
            Some(target_id),
            &format!("disabled {email}"),
        )
        .await?;

        Ok(true)
    })
    .await?;

    if allowed {
        Ok(redirect!(crate::http::handlers::admin::show))
    } else {
        Ok(Redirect::back()
            .with_errors(InvalidInput::new().with("admin", "the last instance admin cannot be disabled")))
    }
}

/// Re-enables a disabled account; audited in the same transaction (L5/T2).
pub async fn enable(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let target_id = target.id;

    db::transaction(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET disabled_at = NULL, updated_at = NOW() WHERE id = {target_id}"
        )
        .statement()
        .await?;

        audit(
            tx,
            user.id,
            "admin.user.enabled",
            Some(target_id),
            &format!("re-enabled {}", User::find_or_fail(target_id).await?.email),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// Resets an account's password to a fresh temporary password (D9): the new
/// password is stored hashed through the same PasswordHash path and the plain
/// temporary password is flashed to the admin exactly once. Audited in the
/// same transaction (T2).
pub async fn reset_password(user: Authenticated<User>, target: User, request: Request) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let target_id = target.id;
    let temp_password = format!("kiln-{}", str::random(24));

    db::transaction(async |tx| {
        let mut target = User::find_or_fail(target_id).await?;

        // A PasswordHash column stores the hash of the text it is given.
        update!(target {
            password: temp_password.as_str()
        })
        .await?;

        audit(
            tx,
            user.id,
            "admin.user.password_reset",
            Some(target_id),
            &format!("reset the password of {}", target.email),
        )
        .await?;

        Ok(())
    })
    .await?;

    request.session()?.flash("temp_password", temp_password);

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// Revokes an account's git access tokens (users.git_token_hash = NULL), so
/// the old token gets 401 on git and API (D9). Audited in the same
/// transaction (T1/T2).
pub async fn revoke_tokens(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let target_id = target.id;

    db::transaction(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET git_token_hash = NULL, updated_at = NOW() WHERE id = {target_id}"
        )
        .statement()
        .await?;

        audit(
            tx,
            user.id,
            "admin.user.tokens_revoked",
            Some(target_id),
            &format!(
                "revoked the git tokens of {}",
                User::find_or_fail(target_id).await?.email
            ),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(crate::http::handlers::admin::show))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsInput {
    #[validate(required, one_of("open", "invite", "closed"))]
    registration_mode: String,
    /// The allowed email domains, one per `allowed_domains[]` field; empty
    /// means no allowlist (enforced in open mode, S3).
    allowed_domains: Option<Vec<String>>,
}

/// Updates the instance registration settings (D5): the singleton row
/// changes, the update is audited in the same transaction, and the new mode
/// takes effect on the public register port (T2).
pub async fn update_settings(
    user: Authenticated<User>,
    input: ValidRequest<SettingsInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::admin, ()).await?;

    let mut domains = input
        .allowed_domains
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|domain| domain.trim().trim_start_matches('@').to_lowercase())
        .filter(|domain| !domain.is_empty())
        .collect::<Vec<_>>();

    domains.sort();
    domains.dedup();

    for domain in &domains {
        if domain.len() > 255
            || domain
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, '@' | '/' | '\\'))
        {
            laravel::validation::invalid!(allowed_domains => "Each entry must be a bare domain, such as example.com.");
        }
    }

    let mode = input.registration_mode.clone();

    db::transaction(async |tx| {
        match InstanceSetting::query().first().await? {
            Some(mut settings) => {
                update!(settings {
                    registration_mode: mode.clone(),
                    allowed_domains: laravel::db::Json(domains.clone()),
                })
                .await?;
            }
            None => {
                create!(InstanceSetting {
                    registration_mode: mode.clone(),
                    allowed_domains: laravel::db::Json(domains.clone()),
                })
                .await?;
            }
        }

        audit(
            tx,
            user.id,
            "admin.settings.updated",
            None,
            &format!(
                "set registration mode to {mode} with {} allowed domain(s)",
                domains.len()
            ),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// D9: the last-admin guard. Locks every admin row `FOR UPDATE` (ordered by
/// id, so racing transactions can't deadlock), then reads the admin count.
/// Returns whether the target is an admin and whether acting on it is
/// allowed — demoting or disabling the sole remaining admin is refused, so
/// the instance is never left without an admin (L2/K5).
async fn admin_guard(tx: &mut AnyTransaction<'_>, target_id: u64) -> laravel::Result<(bool, bool)> {
    db::query!(tx, "SELECT id FROM users WHERE is_admin = TRUE ORDER BY id FOR UPDATE")
        .statement()
        .await?;

    let admins = db::query!(tx, "SELECT COUNT(*) FROM users WHERE is_admin = TRUE")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    let target_is_admin = db::query!(tx, "SELECT is_admin FROM users WHERE id = {target_id}")
        .scalar::<bool>()
        .await?
        .unwrap_or(false);

    Ok((target_is_admin, !(target_is_admin && admins <= 1)))
}

/// One instance-audit row (D7), written in the same transaction as the action.
async fn audit(
    tx: &mut AnyTransaction<'_>,
    actor_id: u64,
    action: &str,
    target_user_id: Option<u64>,
    summary: &str,
) -> laravel::Result<()> {
    db::query!(
        tx,
        "INSERT INTO audit_events (actor_id, action, target_user_id, summary, created_at) VALUES ({actor_id}, {action}, {target_user_id}, {summary}, NOW())"
    )
    .statement()
    .await?;

    Ok(())
}
