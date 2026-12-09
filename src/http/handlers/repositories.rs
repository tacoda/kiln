use laravel::db;
use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::time::ToSpan;
use serde_json::json;

use crate::models::{Build, ChangeRequest, Forge, Issue, Mirror, Repository, RepositoryPolicy, User};
use crate::support;
use crate::workflows::definition;

#[laravel::input]
#[validate(authenticated)]
pub struct NewRepository {
    #[validate(required, max_length(255), regex(r"\A[\w.-]+\z"))]
    name: String,
    description: Option<String>,
    #[validate(required)]
    commands: String,
    /// An existing repository to import: its history is cloned into kiln
    /// and the change cycle starts in the browser.
    #[validate(regex(r"\Ahttps?://\S+\z"))]
    import_url: Option<String>,
    /// Mirror settings; leave the forge empty for a repo that stays local.
    #[validate(one_of("github", "gitlab", "bitbucket", "gitea"))]
    mirror_forge: Option<String>,
    #[validate(regex(r"\A[\w.-]+/[\w.-]+\z"))]
    mirror_remote: Option<String>,
    mirror_token: Option<String>,
    /// The synced branch; empty means the trunk.
    mirror_branch: Option<String>,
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

    // An import: the remote's history becomes this repository's, cloned
    // into the bare repository kiln hosts. A failed clone leaves nothing
    // behind — the row and the directory go, the reason stays.
    if let Some(url) = input.import_url.as_deref().map(str::trim).filter(|url| !url.is_empty()) {
        let clone = Process::new(["git", "clone", "--bare", url, &support::repository_dir(repository.id)])
            .timeout(10.minutes())
            .run()
            .await;

        let cloned = match clone {
            Ok(process) => process.ensure_successful().map_err(laravel::Error::from),
            Err(error) => Err(error),
        };

        if let Err(error) = cloned {
            tokio::fs::remove_dir_all(support::repository_dir(repository.id))
                .await
                .ok();

            repository.delete().await?;

            return Err(support::refused(format!(
                "the import from {url} failed — is the URL reachable and public? ({error})"
            ))
            .into());
        }

        crate::actions::record_journey(
            &repository,
            "repository.imported",
            &format!("imported from {url} — the change cycle starts here"),
            None,
            None,
            None,
            Some(&*user),
        )
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

pub async fn show(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    // CI is either the legacy build commands or workflow files on the trunk.
    let has_ci =
        !repository.commands.0.is_empty() || !crate::support::workflow_files(repository.id, "main").await?.is_empty();

    // The workflows the trunk declares, with their triggers and the inputs
    // a manual run must carry. A file that doesn't parse shows its error —
    // the same loud failure the firing would raise.
    let mut workflows = Vec::new();

    for (path, text) in support::workflow_files(repository.id, "main").await? {
        match definition::parse(&path, &text) {
            Ok(workflow) => workflows.push(json!({
                "path": path,
                "name": workflow.name,
                "triggers": workflow
                    .trigger
                    .named()
                    .iter()
                    .map(|(trigger, _)| trigger.clone())
                    .collect::<Vec<_>>(),
                "manual": workflow.manual(),
                "inputs": workflow
                    .inputs
                    .iter()
                    .map(|(name, input)| json!({
                        "name": name,
                        "type": input.r#type,
                        "required": input.required,
                        "default": input.default,
                        "choices": input.choices,
                        "description": input.description,
                    }))
                    .collect::<Vec<_>>(),
            })),
            Err(error) => workflows.push(json!({
                "path": path,
                "error": error.to_string(),
            })),
        }
    }

    let builds = repository.builds().order_by(Build::id.desc()).limit(20).get().await?;

    let issues = repository.issues().order_by(Issue::id.desc()).limit(20).get().await?;

    let change_requests = repository
        .change_requests()
        .order_by(ChangeRequest::id.desc())
        .limit(20)
        .get()
        .await?;

    let clone_url = format!("{}/git/{}", laravel::config::config().app.url, repository.id);

    // The deploy story: the repository's targets, and what is live where.
    let environments = crate::models::Environment::query()
        .filter(crate::models::Environment::repository_id.eq(repository.id))
        .get()
        .await?;

    let deployments = crate::models::Deployment::query()
        .filter(crate::models::Deployment::repository_id.eq(repository.id))
        .order_by(crate::models::Deployment::id.desc())
        .limit(10)
        .with(crate::models::Deployment::approver)
        .get()
        .await?;

    Ok(inertia::render(
        "Repositories/Show",
        props! {
            repository,
            workflows,
            builds,
            issues,
            change_requests,
            environments,
            deployments,
            can_write,
            has_ci,
            clone_url,
        },
    ))
}
