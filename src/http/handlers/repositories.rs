use laravel::db;
use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Build, ChangeRequest, Forge, Issue, JourneyEvent, Mirror, Repository, RepositoryPolicy, User};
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
    /// The synced branch; empty means the trunk.
    mirror_branch: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    // The user's repositories: owned, plus ones they hold a membership in.
    let member_ids: Vec<u64> = crate::models::Membership::query()
        .filter(crate::models::Membership::user_id.eq(user.id))
        .pluck(crate::models::Membership::repository_id)
        .await?;

    let repositories = Repository::query()
        .filter(Repository::user_id.eq(user.id) | Repository::id.is_in(member_ids))
        .order_by(Repository::id.desc())
        .get()
        .await?;

    // The journey feed: the most recent events across the user's repositories.
    let repository_ids: Vec<u64> = repositories.iter().map(|repository| repository.id).collect();

    let journey = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.is_in(repository_ids))
        .order_by(JourneyEvent::id.desc())
        .limit(30)
        .with(JourneyEvent::repository)
        .with(JourneyEvent::actor)
        .get()
        .await?;

    Ok(inertia::render("Dashboard", props! { repositories, journey }))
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
                branch: input.mirror_branch.as_deref().unwrap_or("main").to_owned(),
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

    let has_ci = !repository.commands.0.is_empty();

    let builds = repository.builds().order_by(Build::id.desc()).limit(20).get().await?;

    let issues = repository.issues().order_by(Issue::id.desc()).limit(20).get().await?;

    let change_requests = repository
        .change_requests()
        .order_by(ChangeRequest::id.desc())
        .limit(20)
        .get()
        .await?;

    let clone_url = format!("{}/git/{}", laravel::config::config().app.url, repository.id);

    Ok(inertia::render(
        "Repositories/Show",
        props! {
            repository,
            builds,
            issues,
            change_requests,
            can_write,
            has_ci,
            clone_url,
        },
    ))
}
