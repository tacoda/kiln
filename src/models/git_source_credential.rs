use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, create, model, update};
use laravel::time::Timestamp;

use crate::models::User;

/// One user's stored credential for a git host: which host, and the encrypted
/// token git presents for it. Only the normalized host is ever listed back
/// (K4); the token never serializes and never leaves the server (K1).
#[model]
pub struct GitSourceCredential {
    pub id: u64,
    pub user_id: u64,
    /// The normalized bare host, such as `github.com` or `gitea.example:8443`.
    pub host: String,
    #[serde(skip)]
    pub token: Encrypted<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl GitSourceCredential {
    /// Normalizes a host for storage and matching (K3): trimmed, lowercased,
    /// with one trailing dot removed. A port stays part of the key. The
    /// normalization itself lives in the shared git source channel.
    pub fn normalize_host(host: &str) -> String {
        crate::support::git_source::normalize_host(host)
    }

    /// Whether a normalized value is a bare host: labels of letters, digits,
    /// hyphens, dots and underscores, optionally followed by one `:port` —
    /// no scheme, userinfo, path or whitespace.
    pub fn is_bare_host(host: &str) -> bool {
        let (name, port) = match host.split_once(':') {
            Some((name, port)) => (name, Some(port)),
            None => (host, None),
        };

        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return false;
        }

        match port {
            None => true,
            Some(port) => !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()),
        }
    }

    /// The normalized hosts a user has credentials for, oldest-key order —
    /// host strings only, so the page can never carry a token (K4).
    pub async fn hosts_of(user: &User) -> laravel::Result<Vec<String>> {
        Ok(GitSourceCredential::query()
            .filter(GitSourceCredential::user_id.eq(user.id))
            .order_by(GitSourceCredential::host.asc())
            .get()
            .await?
            .into_iter()
            .map(|credential| credential.host)
            .collect())
    }

    /// Stores the credential for a host, replacing the token when the same
    /// normalized host is stored again (upsert on the unique user_id+host).
    pub async fn store(user: &User, host: &str, token: &str) -> laravel::Result<()> {
        let host = Self::normalize_host(host);

        if let Some(mut existing) = GitSourceCredential::query()
            .filter(GitSourceCredential::user_id.eq(user.id) & GitSourceCredential::host.eq(&host))
            .first()
            .await?
        {
            update!(existing {
                token: token.to_owned()
            })
            .await?;

            return Ok(());
        }

        create!(GitSourceCredential {
            user,
            host,
            token: token.to_owned(),
        })
        .await?;

        Ok(())
    }

    /// Deletes the user's credential for a host, if one is stored.
    pub async fn delete_for(user: &User, host: &str) -> laravel::Result<()> {
        let host = Self::normalize_host(host);

        GitSourceCredential::query()
            .filter(GitSourceCredential::user_id.eq(user.id) & GitSourceCredential::host.eq(&host))
            .delete()
            .await?;

        Ok(())
    }
}
