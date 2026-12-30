use laravel::config::Section;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions;
use crate::config::llm::Llm;
use crate::http::handlers::repositories;
use crate::models::{Build, BuildStatus, ChangeRequest, Membership, Mirror, Repository, RepositoryPolicy, Role, User};
use crate::services;
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct RepositorySettings {
    #[validate(max_length(255), regex(r"\A[\w.-]+\z"))]
    name: Option<String>,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(max_length(255))]
    default_branch: Option<String>,
}

/// Admin-only settings: rename, description, and the default branch. Clone
/// URLs are repository-id based, so a rename never breaks them. Changing the
/// default branch moves HEAD, which is what the trunk hook and the HTTP push
/// guard read, so protection follows; a mirror that tracked the old default
/// follows it too.
pub async fn update(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<RepositorySettings>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let mut repository = repository;

    if let Some(name) = input.name.as_deref().map(str::trim).filter(|name| !name.is_empty())
        && name != repository.name
    {
        let clash = Repository::query()
            .filter(Repository::user_id.eq(repository.user_id) & Repository::name.eq(name))
            .get()
            .await?;

        if clash.iter().any(|other| other.id != repository.id) {
            return Err(support::refused(format!("you already have a repository named '{name}'")).into());
        }

        let old = repository.name.clone();

        update!(repository { name: name.to_owned() }).await?;

        actions::record_journey(
            &repository,
            "repository.renamed",
            &format!("{} renamed the repository from '{old}' to '{name}'", user.name),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    if let Some(description) = &input.description {
        let trimmed = description.trim();

        let description = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        };

        if repository.description != description {
            update!(repository {
                description: description.clone()
            })
            .await?;

            actions::record_journey(
                &repository,
                "repository.description_changed",
                &format!(
                    "{} updated the description{}",
                    user.name,
                    description
                        .as_deref()
                        .map(|text| format!(": {text}"))
                        .unwrap_or_else(|| " (cleared)".to_owned())
                ),
                None,
                None,
                None,
                Some(&user),
            )
            .await?;
        }
    }

    if let Some(branch) = input.default_branch.as_deref().map(str::trim).filter(|b| !b.is_empty()) {
        let current = support::default_branch(repository.id).await?;

        if branch != current {
            support::set_default_branch(repository.id, branch).await?;

            // A mirror synced from the old default follows the new one.
            if let Some(mut mirror) = Mirror::query()
                .filter(Mirror::repository_id.eq(repository.id) & Mirror::branch.eq(&current))
                .first()
                .await?
            {
                update!(mirror {
                    branch: branch.to_owned()
                })
                .await?;
            }

            actions::record_journey(
                &repository,
                "repository.default_branch_changed",
                &format!(
                    "{} changed the default branch from '{current}' to '{branch}' — lands and mirror syncs follow it",
                    user.name
                ),
                None,
                None,
                None,
                Some(&user),
            )
            .await?;
        }
    }

    Ok(redirect!(repositories::show, &repository))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RepositoryLlmConnection {
    #[validate(required, one_of("anthropic"))]
    provider: String,
    base_url: Option<String>,
    api_key: Option<String>,
    #[validate(max_length(255))]
    model: Option<String>,
}

/// Connects the repository's own LLM provider for agent runs on it, admin-only.
/// The key is stored encrypted and never serialized; leaving it out keeps the
/// stored one, so replacing other fields never wipes the key.
pub async fn store_llm(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<RepositoryLlmConnection>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let mut repository = repository;

    if input.api_key.is_none() && repository.llm_api_key.is_none() {
        laravel::validation::invalid!(api_key => "An API key is required the first time you connect a provider.");
    }

    update!(repository {
        llm_provider: Some(input.provider),
        llm_base_url: input.base_url,
        llm_model: input.model,
    })
    .await?;

    if let Some(api_key) = input.api_key {
        update!(repository { llm_api_key: api_key }).await?;
    }

    actions::record_journey(
        &repository,
        "repository.llm_connected",
        &format!("{} connected the repository's agent provider", user.name),
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(repositories::show, &repository))
}

/// Clears only the stored API key, leaving provider, base URL and model intact.
pub async fn clear_llm(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let mut repository = repository;

    update!(repository {
        llm_api_key: None::<String>
    })
    .await?;

    Ok(redirect!(repositories::show, &repository))
}

/// Verifies the repository provider with one small safe request and flashes
/// the outcome; nothing is stored.
pub async fn test_llm(
    user: Authenticated<User>,
    repository: Repository,
    llm: Section<Llm>,
    request: Request,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let owner = repository.user().first_or_fail().await?;

    let Some(credentials) = services::llm::resolve_for_repository(&repository, &owner, llm) else {
        request.session()?.flash("llm_test_ok", false);
        request.session()?.flash(
            "llm_test_error",
            "no provider connected yet — connect one first".to_owned(),
        );

        return Ok(redirect!(repositories::show, &repository));
    };

    match services::llm::test_connection(&credentials).await {
        Ok(()) => {
            request.session()?.flash("llm_test_ok", true);
            request.session()?.flash("llm_test_error", "".to_owned());
        }
        Err(error) => {
            request.session()?.flash("llm_test_ok", false);
            request.session()?.flash("llm_test_error", error.to_string());
        }
    }

    Ok(redirect!(repositories::show, &repository))
}

pub async fn archive(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let mut repository = repository;

    if !repository.archived {
        update!(repository { archived: true }).await?;

        actions::record_journey(
            &repository,
            "repository.archived",
            &format!("{} archived the repository — it is now read-only", user.name),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(repositories::show, &repository))
}

pub async fn unarchive(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let mut repository = repository;

    if repository.archived {
        update!(repository { archived: false }).await?;

        actions::record_journey(
            &repository,
            "repository.unarchived",
            &format!("{} unarchived the repository — writes are open again", user.name),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(repositories::show, &repository))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransferOwnership {
    #[validate(required)]
    user_id: u64,
}

/// The owner hands the repository to an admin or write member. The old
/// owner stays on as an admin member; the new owner's membership goes away,
/// since ownership itself is the access. Owner-only actions follow the new
/// owner because the policy checks `user_id`.
pub async fn transfer(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<TransferOwnership>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if repository.user_id != user.id {
        return Err(support::refused("only the repository owner can transfer ownership").into());
    }

    let Some(target) = User::find(input.user_id).await? else {
        return Err(support::refused("no account has that id").into());
    };

    if target.id == repository.user_id {
        return Err(support::refused("the repository already belongs to that account").into());
    }

    let membership = Membership::query()
        .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(target.id))
        .first()
        .await?
        .ok_or_else(|| support::refused("the new owner must be an admin or write member of this repository"))?;

    if !matches!(membership.role, Role::Admin | Role::Write) {
        return Err(support::refused("the new owner must be an admin or write member of this repository").into());
    }

    let mut repository = repository;

    let old_owner_id = repository.user_id;

    db::transaction(async |_| {
        if let Some(mut existing) = Membership::query()
            .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(old_owner_id))
            .first()
            .await?
        {
            update!(existing { role: Role::Admin }).await?;
        } else {
            create!(Membership {
                repository_id: repository.id,
                user_id: old_owner_id,
                role: Role::Admin,
            })
            .await?;
        }

        membership.delete().await?;

        update!(repository { user_id: target.id }).await?;

        Ok(())
    })
    .await?;

    actions::record_journey(
        &repository,
        "repository.transferred",
        &format!("{} transferred ownership to {}", user.name, target.name),
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(repositories::show, &repository))
}

/// A member leaves the repository. The owner cannot leave without
/// transferring ownership first.
pub async fn leave(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    if repository.user_id == user.id {
        return Err(support::refused("the owner cannot leave their own repository — transfer ownership first").into());
    }

    let Some(membership) = Membership::query()
        .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(user.id))
        .first()
        .await?
    else {
        return Err(support::refused("you are not a member of this repository").into());
    };

    membership.delete().await?;

    actions::record_journey(
        &repository,
        "member.left",
        &format!("{} left the repository", user.name),
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(Redirect::to("/"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteRepository {
    #[validate(required)]
    confirm: String,
}

/// Deletes the repository: the row first (every relation cascades, so a
/// failure before this point leaves the repository fully visible and
/// intact), then the storage — bare repo, worktrees, merge and build
/// directories, artifacts, and the init scratch directory.
pub async fn destroy(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<DeleteRepository>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if input.confirm.trim() != repository.name {
        return Err(support::refused(format!("type '{}' to confirm the deletion", repository.name)).into());
    }

    let active = Build::query()
        .filter(
            Build::repository_id.eq(repository.id)
                & (Build::status.eq(BuildStatus::Queued) | Build::status.eq(BuildStatus::Running)),
        )
        .first()
        .await?;

    if let Some(build) = active {
        return Err(support::refused(format!(
            "run #{} is still active — wait for it to finish or cancel it before deleting the repository",
            build.id
        ))
        .into());
    }

    let change_requests = ChangeRequest::query()
        .filter(ChangeRequest::repository_id.eq(repository.id))
        .get()
        .await?;

    let builds = Build::query()
        .filter(Build::repository_id.eq(repository.id))
        .get()
        .await?;

    actions::record_journey(
        &repository,
        "repository.deleted",
        &format!("{} deleted the repository '{}'", user.name, repository.name),
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    let repository_id = repository.id;

    repository.delete().await?;

    let mut paths = vec![
        support::repository_dir(repository_id),
        laravel::config::config()
            .app
            .storage_path(format!("init/{repository_id}"))
            .display()
            .to_string(),
    ];

    for change_request in &change_requests {
        paths.push(support::worktree_dir(change_request.id));
        paths.push(support::merge_dir(change_request.id));
    }

    for build in &builds {
        paths.push(support::build_dir(build.id));
        paths.push(support::artifact_store::root(build.id).display().to_string());
    }

    for path in paths {
        let _ = tokio::fs::remove_dir_all(&path).await;
    }

    Ok(Redirect::to("/"))
}
