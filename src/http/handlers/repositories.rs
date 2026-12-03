use laravel::db;
use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::git;
use crate::models::{Build, Forge, Issue, Mirror, PullRequest, Repository, RepositoryPolicy, User};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewRepository {
    #[validate(required, max_length(255), regex(r"\A[\w.-]+\z"))]
    name: String,
    description: Option<String>,
    #[validate(required)]
    commands: String,
    /// Mirror settings; leave the forge empty for a repo that stays local.
    #[validate(one_of("github", "gitlab", "bitbucket", "gitea"))]
    mirror_forge: Option<String>,
    #[validate(regex(r"\A[\w.-]+/[\w.-]+\z"))]
    mirror_remote: Option<String>,
    mirror_token: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let repositories = Repository::query()
        .filter(Repository::user_id.eq(user.id))
        .order_by(Repository::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Dashboard", props! { repositories }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewRepository>) -> laravel::Result<Redirect> {
    let commands: Vec<String> = input
        .commands
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();

    let forge = input.mirror_forge.as_deref().map(|forge| match forge {
        "gitlab" => Forge::Gitlab,
        "bitbucket" => Forge::Bitbucket,
        "gitea" => Forge::Gitea,
        _ => Forge::Github,
    });

    // A repository and its mirror row commit together, so a repo never
    // exists without the mirror its owner asked for.
    let repository = db::transaction(async |_| {
        let repository = create!(Repository {
            user: &*user,
            name: &input.name,
            description: &input.description,
            commands: (Json(commands)),
        })
        .await?;

        if let Some(forge) = forge {
            create!(Mirror {
                repository: &repository,
                forge,
                remote: input.mirror_remote.as_deref().unwrap_or_default(),
                token: input.mirror_token.as_deref().unwrap_or_default(),
                enabled: true,
            })
            .await?;
        }

        Ok(repository)
    })
    .await?;

    support::create_repository(repository.id).await?;

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

pub async fn show(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    let builds = repository.builds().order_by(Build::id.desc()).limit(20).get().await?;

    let issues = repository.issues().order_by(Issue::id.desc()).limit(20).get().await?;

    let pull_requests = repository
        .pull_requests()
        .order_by(PullRequest::id.desc())
        .limit(20)
        .get()
        .await?;

    let clone_url = route!(git::info_refs, &repository, "")?;

    Ok(inertia::render(
        "Repositories/Show",
        props! {
            repository,
            builds,
            issues,
            pull_requests,
            can_write,
            clone_url,
        },
    ))
}
