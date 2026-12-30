use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::repositories;
use crate::models::{Forge, Mirror, Repository, RepositoryPolicy, User};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewMirror {
    #[validate(required, one_of("github", "gitlab", "bitbucket", "gitea"))]
    forge: String,
    #[validate(required, regex(r"\A[\w.-]+/[\w.-]+/[\w.-]+\z"))]
    remote: String,
    /// An empty token on an existing mirror keeps the stored one, so the
    /// form never has to reveal it to replace the rest.
    token: Option<String>,
    branch: Option<String>,
}

fn forge_of(name: &str) -> Forge {
    match name {
        "gitlab" => Forge::Gitlab,
        "bitbucket" => Forge::Bitbucket,
        "gitea" => Forge::Gitea,
        _ => Forge::Github,
    }
}

/// Creates or edits the repository's mirror. The synced branch defaults to
/// the repository's actual default branch, not a hardcoded trunk name.
pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewMirror>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let forge = forge_of(&input.forge);

    let branch = match input.branch.as_deref().map(str::trim).filter(|b| !b.is_empty()) {
        Some(branch) => {
            support::validate_branch_name(branch).map_err(laravel::Error::from)?;

            branch.to_owned()
        }
        // The repository's actual default, which a default-branch change moves.
        None => support::default_branch(repository.id).await?,
    };

    let token = input.token.as_deref().map(str::trim).filter(|t| !t.is_empty());

    let existing = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id))
        .first()
        .await?;

    match existing {
        Some(mut mirror) => {
            // An empty token keeps the stored one; the form never sends it back.
            if let Some(token) = token {
                update!(mirror {
                    token: token.to_owned()
                })
                .await?;
            }

            // Editing keeps the current enabled state; the enable/disable
            // actions own that flag.
            update!(mirror {
                forge,
                remote: &input.remote,
                branch: &branch,
            })
            .await?;

            // The history names the forge and remote — never the token.
            actions::record_journey(
                &repository,
                "mirror.updated",
                &format!(
                    "{} updated the mirror ({} {} → {})",
                    user.name, input.forge, input.remote, branch
                ),
                None,
                None,
                None,
                Some(&user),
            )
            .await?;
        }
        None => {
            let Some(token) = token else {
                return Err(support::refused("a token is required to create a mirror").into());
            };

            create!(Mirror {
                last_error: None,
                repository: &repository,
                forge,
                remote: &input.remote,
                branch: &branch,
                token: token.to_owned(),
                enabled: true,
            })
            .await?;

            actions::record_journey(
                &repository,
                "mirror.added",
                &format!("{} added a {} mirror for {}", user.name, input.forge, input.remote),
                None,
                None,
                None,
                Some(&user),
            )
            .await?;
        }
    }
    }

    Ok(redirect!(repositories::show, &repository))
}

/// Disables the mirror: syncs stop, the row and its token stay.
pub async fn destroy(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if let Some(mut mirror) = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id))
        .first()
        .await?
    {
        update!(mirror { enabled: false }).await?;

        actions::record_journey(
            &repository,
            "mirror.disabled",
            &format!("{} disabled the mirror to {}", user.name, mirror.remote),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(repositories::show, &repository))
}

/// Re-enables a disabled mirror; catch-up syncs resume on the next push.
pub async fn enable(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if let Some(mut mirror) = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id))
        .first()
        .await?
    {
        update!(mirror { enabled: true }).await?;

        actions::record_journey(
            &repository,
            "mirror.enabled",
            &format!("{} enabled the mirror to {}", user.name, mirror.remote),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(repositories::show, &repository))
}
