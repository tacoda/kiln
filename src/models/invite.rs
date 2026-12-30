use laravel::db::{self, AnyTransaction};
use laravel::model::{BelongsTo, create, model};
use laravel::str;
use laravel::time::{Dates, Timestamp, ToSpan};
use sha2::{Digest, Sha256};

use crate::models::User;

/// The prefix every invite token carries in its link, so a leaked token is
/// recognizable as an invite (D6).
pub const INVITE_TOKEN_PREFIX: &str = "kiln_invite_";

/// A single-use, expiring registration invite (D6). Only the token's SHA-256
/// is stored; the plain token exists only in the one flashed link.
#[model]
pub struct Invite {
    pub id: u64,
    /// The SHA-256 of the token; the token itself is never stored.
    #[serde(skip)]
    pub token_hash: String,
    /// The email the invite is bound to; `None` invites anyone (D5).
    pub email: Option<String>,
    pub expires_at: Timestamp,
    pub used_at: Option<Timestamp>,
    pub used_by: Option<u64>,
    pub revoked_at: Option<Timestamp>,
    pub created_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "used_by")]
    pub used_by_user: BelongsTo<Option<User>>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

/// The derived state of an invite row (F296): one label the admin list shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InviteStatus {
    Pending,
    Used,
    Expired,
    Revoked,
}

impl InviteStatus {
    pub fn label(&self) -> &'static str {
        match self {
            InviteStatus::Pending => "pending",
            InviteStatus::Used => "used",
            InviteStatus::Expired => "expired",
            InviteStatus::Revoked => "revoked",
        }
    }
}

/// The loser of a race on one invite: the atomic consume found the invite
/// already used, so the registration that created this user must roll back.
#[derive(Debug, thiserror::Error)]
#[error("another registration consumed this invite first")]
pub struct InviteConsumed;

impl Invite {
    /// Issues a new invite and stores only its hash (the git-token issue
    /// pattern). Returns the plain token for the one response that may show
    /// it, plus the stored row.
    pub async fn issue(
        email: Option<String>,
        expires_in_hours: u64,
        created_by: u64,
    ) -> laravel::Result<(String, Invite)> {
        let token = format!("{INVITE_TOKEN_PREFIX}{}", str::random(32));
        let hours = i64::try_from(expires_in_hours).unwrap_or(i64::MAX);
        let expires_at = laravel::now().plus(hours.hours()).timestamp();

        let invite = create!(Invite {
            token_hash: Self::hash_of(&token),
            email,
            expires_at,
            created_by,
        })
        .await?;

        Ok((token, invite))
    }

    /// The hash a token is stored under (D6): the unkeyed hash of a 32-random-
    /// character token can't be reversed.
    pub fn hash_of(token: &str) -> String {
        hex::encode(Sha256::digest(token.as_bytes()))
    }

    /// The register link a plain token maps to (F317/F318).
    pub fn link_for(token: &str) -> String {
        format!("/register?invite={token}")
    }

    /// Looks an invite up by its plain token, hashing it the way it was stored.
    pub async fn find_by_token(token: &str) -> laravel::Result<Option<Invite>> {
        Self::first_where(Invite::token_hash.eq(Self::hash_of(token))).await
    }

    /// The derived state: revoked wins over used, used over expired, and an
    /// unused, unrevoked invite past its expiry is expired.
    pub fn status(&self) -> InviteStatus {
        if self.revoked_at.is_some() {
            InviteStatus::Revoked
        } else if self.used_at.is_some() {
            InviteStatus::Used
        } else if self.expires_at.is_past() {
            InviteStatus::Expired
        } else {
            InviteStatus::Pending
        }
    }

    /// Whether the invite is bound to the given email: an unbound invite
    /// allows anyone, a bound one only its own email, case-insensitively
    /// (registration lowercases emails, D5).
    pub fn allows_email(&self, email: &str) -> bool {
        match &self.email {
            None => true,
            Some(bound) => bound.eq_ignore_ascii_case(email),
        }
    }

    /// Whether the invite still authorizes a registration by this email:
    /// unused, unrevoked, unexpired, and not bound to another email.
    pub fn is_valid_for(&self, email: &str) -> bool {
        self.is_open() && self.allows_email(email)
    }

    /// Whether the invite is still open, before the registering email is
    /// known: unused, unrevoked, and unexpired.
    pub fn is_open(&self) -> bool {
        self.used_at.is_none() && self.revoked_at.is_none() && self.expires_at.is_future()
    }

    /// D6/L1: the single atomic consume — one conditional UPDATE that sets
    /// used_at/used_by only while the invite is still unused, unrevoked, and
    /// unexpired. Returns whether this call consumed it; a racing call that
    /// loses gets `false` and must roll its transaction back.
    pub async fn consume(&self, tx: &mut AnyTransaction<'_>, user_id: u64) -> laravel::Result<bool> {
        let invite_id = self.id;

        let result = db::query!(
            tx,
            "UPDATE invites SET used_at = NOW(), used_by = {user_id}, updated_at = NOW()
             WHERE id = {invite_id} AND used_at IS NULL AND revoked_at IS NULL AND expires_at > NOW()"
        )
        .statement()
        .await?;

        Ok(result.rows_affected() == 1)
    }

    /// Marks the invite revoked; already-revoked invites stay revoked.
    pub async fn revoke(&self, tx: &mut AnyTransaction<'_>) -> laravel::Result<bool> {
        let invite_id = self.id;

        let result = db::query!(
            tx,
            "UPDATE invites SET revoked_at = NOW(), updated_at = NOW() WHERE id = {invite_id} AND revoked_at IS NULL"
        )
        .statement()
        .await?;

        Ok(result.rows_affected() == 1)
    }
}
