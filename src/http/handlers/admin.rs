use laravel::db::{self, AnyTransaction};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;
use serde::Serialize;

use crate::models::{Invite, User, UserPolicy};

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

/// The instance admin page: the invite list with each invite's state and the
/// one-shot link flash from the create response (D3: authorized here, never
/// by hiding the page).
pub async fn show(user: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    user.authorize(UserPolicy::admin, ()).await?;

    // The plain link is flashed once, on the response that created the
    // invite; the database only holds the token's hash.
    let invite_link: Option<String> = request.session()?.pull("invite_link");

    let invites = Invite::query().order_by(Invite::id.desc()).get().await?;

    let used_by_ids: Vec<u64> = invites.iter().filter_map(|invite| invite.used_by).collect();

    let mut emails = std::collections::HashMap::new();

    if !used_by_ids.is_empty() {
        for account in User::query().filter(User::id.is_in(used_by_ids)).get().await? {
            emails.insert(account.id, account.email);
        }
    }

    let rows = invites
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

    Ok(inertia::render(
        "Admin",
        props! {
            invite_link,
            invites => rows,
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
            &format!("revoked invite #{}", invite.id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(crate::http::handlers::admin::show))
}

/// One instance-audit row (D7), written in the same transaction as the action.
async fn audit(tx: &mut AnyTransaction<'_>, actor_id: u64, action: &str, summary: &str) -> laravel::Result<()> {
    db::query!(
        tx,
        "INSERT INTO audit_events (actor_id, action, target_user_id, summary, created_at) VALUES ({actor_id}, {action}, NULL, {summary}, NOW())"
    )
    .statement()
    .await?;

    Ok(())
}
