use laravel::db;
use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    Build, ChangeRequest, Forge, GitSourceCredential, Issue, Membership, Mirror, Repository, RepositoryPolicy, User,
    WorkflowPause,
};
use crate::support;
use crate::workflows::definition;

#[laravel::input]
#[validate(authenticated)]
pub struct NewRepository {
    #[validate(required, max_length(255), regex(r"\A[\w.-]+\z"), unique(Repository::name))]
    name: String,
    description: Option<String>,
    /// Legacy per-line build commands. The new page never sends them; they
    /// stay accepted so existing stored commands keep working.
    commands: Option<String>,
    /// Seed the starter `.kiln/workflows/ci.toml` when no commands are given;
    /// on unless the form says otherwise.
    starter_ci: Option<bool>,
    /// An existing repository to import: its history is cloned into kiln
    /// and the change cycle starts in the browser. http(s) and local
    /// file:// URLs only; a URL with embedded user:pass@ credentials is
    /// refused here, before any clone runs (K2).
    #[validate(regex(r"\A(?:https?|file)://[^\s@]+\z"))]
    import_url: Option<String>,
    /// Mirror settings; leave the forge empty for a repo that stays local.
    #[validate(one_of("github", "gitlab", "bitbucket", "gitea"))]
    mirror_forge: Option<String>,
    #[validate(regex(r"\A[\w.-]+/[\w.-]+/[\w.-]+\z"))]
    mirror_remote: Option<String>,
    mirror_token: Option<String>,
    /// The synced branch; empty means the default branch.
    mirror_branch: Option<String>,
}

/// The focused create/import page at its own address. It advertises no
/// legacy per-line commands field. The user's stored git source hosts ride
/// along as host strings only, so the import field can hint when the typed
/// URL's host has a credential — no token ever crosses this prop (K1/K4).
pub async fn new(user: Authenticated<User>) -> laravel::Result<Page> {
    let git_source_hosts = GitSourceCredential::hosts_of(&user.0).await?;

    Ok(inertia::render(
        "Repositories/New",
        props! {
            git_source_hosts => &git_source_hosts,
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewRepository>) -> laravel::Result<Redirect> {
    let commands: Vec<String> = input
        .commands
        .as_deref()
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();

    let starter_ci = input.starter_ci.unwrap_or(true);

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
            archived: false,
            user: &*user,
            name: &input.name,
            description: &input.description,
            commands: (Json(commands)),
        })
        .await?;

        if let Some(forge) = forge {
            create!(Mirror {
                last_error: None,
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

    let import_url = input
        .import_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned);

    // An import clones the remote's history into a fresh directory. A new
    // repository is seeded with a first commit and a starter workflow, so a
    // browser-only user can cut the first change request from a real default branch.
    if let Some(url) = &import_url {
        // Scheme and userinfo rules run before any network call (K2); the
        // input regex already gates the shape, this is the second gate.
        let parsed = support::git_source::parse_import_url(url)?;

        // A stored credential attaches only to an exact https host match
        // (L1); http and file URLs, and hosts without a stored credential,
        // clone exactly as before with no credential env (K11).
        let credential = if parsed.scheme == "https" {
            GitSourceCredential::query()
                .filter(GitSourceCredential::user_id.eq(user.id) & GitSourceCredential::host.eq(&parsed.host))
                .first()
                .await?
                .map(|credential| (credential.host.clone(), (*credential.token).clone()))
        } else {
            None
        };

        // The clone lands in a staging directory and moves into place, so a
        // failure leaves no repository directory and no staging directory (K7).
        let cloned = support::git_source::clone_bare(
            url,
            repository.id,
            credential.as_ref().map(|(host, token)| (host.as_str(), token.as_str())),
        )
        .await;

        if let Err(error) = cloned {
            tokio::fs::remove_dir_all(support::repository_dir(repository.id))
                .await
                .ok();

            repository.delete().await?;

            // The refusal is sanitized: no token (raw or percent-encoded),
            // no userinfo, no private IP metadata survives in it (K8, L2).
            // Every token the user holds is a secret — git output can quote
            // any of them, not only the credential this clone carried.
            let tokens = support::git_source::user_secret_tokens(user.id).await?;
            let secrets: Vec<&str> = tokens.iter().map(String::as_str).collect();
            let message = format!("the import from {url} failed — is the URL reachable and public? ({error})");

            return Err(support::refused(support::git_source::sanitize_error(&message, &secrets)).into());
        }

        support::configure_repository(repository.id).await?;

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
    } else {
        support::create_repository(repository.id).await?;

        if let Err(error) = support::seed_repository(
            repository.id,
            &repository.name,
            repository.description.as_deref().unwrap_or(""),
            &repository.commands.0,
            starter_ci,
        )
        .await
        {
            tokio::fs::remove_dir_all(support::repository_dir(repository.id))
                .await
                .ok();

            repository.delete().await?;

            // K8: sanitized on this failure path too — no token or private IP
            // metadata may survive into the refusal.
            let tokens = support::git_source::user_secret_tokens(user.id).await?;
            let secrets: Vec<&str> = tokens.iter().map(String::as_str).collect();

            return Err(support::refused(support::git_source::sanitize_error(
                &format!("the repository was created but its first commit failed: {error}"),
                &secrets,
            ))
            .into());
        }

        crate::actions::record_journey(
            &repository,
            "repository.created",
            &format!("{} created the repository", user.name),
            None,
            None,
            None,
            Some(&*user),
        )
        .await?;
    }

    support::install_default_branch_hook(repository.id).await?;

    // The synced branch defaults to the repository's actual default branch
    // (an import's trunk, not a hardcoded name), readable now that the bare
    // repository exists.
    let mirror_branch_given = input
        .mirror_branch
        .as_deref()
        .map(str::trim)
        .filter(|branch| !branch.is_empty())
        .is_some();

    if forge.is_some()
        && !mirror_branch_given
        && let Some(mut mirror) = Mirror::query()
            .filter(Mirror::repository_id.eq(repository.id))
            .first()
            .await?
    {
        let branch = support::default_branch(repository.id).await?;

        update!(mirror { branch: &branch }).await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

pub async fn show(user: Authenticated<User>, repository: Repository, request: Request) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    let can_admin = user.can(RepositoryPolicy::admin, &repository).await?;

    // The repo provider test-connection result is flashed once, like the git token.
    let llm_test_ok: Option<bool> = request.session()?.pull("llm_test_ok");
    let llm_test_error: Option<String> = request.session()?.pull("llm_test_error");

    let owner = repository.user().first_or_fail().await?;

    let memberships = Membership::query()
        .filter(Membership::repository_id.eq(repository.id))
        .get()
        .await?;

    let mut members = Vec::new();

    for membership in memberships {
        let person = User::find_or_fail(membership.user_id).await?;

        members.push(json!({
            "id": membership.id,
            "user_id": membership.user_id,
            "role": membership.role,
            "user": { "name": person.name, "email": person.email },
        }));
    }

    let owner = json!({ "name": owner.name, "email": owner.email });

    let default_branch = support::default_branch(repository.id).await?;

    // CI is either the legacy build commands or workflow files on the default branch.
    let has_ci = !repository.commands.0.is_empty()
        || !crate::support::workflow_files(repository.id, &default_branch)
            .await?
            .is_empty();

    // The workflows the default branch declares, with their triggers and the
    // inputs a manual run must carry. A file that doesn't parse shows its
    // error — the same loud failure the firing would raise. Each card also
    // carries its pause state, so the Workflows tab can badge paused
    // workflows and link to their pages.
    let paused_paths: Vec<String> = WorkflowPause::query()
        .filter(WorkflowPause::repository_id.eq(repository.id))
        .get()
        .await?
        .into_iter()
        .map(|pause| pause.path)
        .collect();

    let mut workflows = Vec::new();

    for (path, text) in support::workflow_files(repository.id, &default_branch).await? {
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
                "paused": paused_paths.contains(&path),
            })),
            Err(error) => workflows.push(json!({
                "path": path,
                "error": error.to_string(),
                "paused": paused_paths.contains(&path),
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

    // The Branches tab reads the branch list: every ref with its head,
    // progress against the default branch, latest run, and change requests.
    let branches = crate::http::handlers::branches::summaries(&repository).await?;

    // The mirror row, for the Settings and Mirror tabs. The token is
    // encrypted and skipped by serialization, so it never reaches the page.
    let mirror = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id))
        .first()
        .await?;

    // The Code tab reads the root tree of the default branch. An empty
    // repository (no commits yet) shows an empty tree.
    let code = match support::resolve_branch(repository.id, &default_branch).await? {
        Some(_) => json!({
            "ref": default_branch,
            "entries": support::tree_at_ref(repository.id, &default_branch, "").await?,
        }),
        None => json!({ "ref": default_branch, "entries": Vec::<support::TreeEntry>::new() }),
    };

    // The deploy story: the repository's targets, and what is live where.
    // The page gets the write-only summary projection — key names, secret
    // flags and last-updated metadata, never a value (D4/K1).
    let environments = crate::models::Environment::query()
        .filter(crate::models::Environment::repository_id.eq(repository.id))
        .get()
        .await?;
    let environments: Vec<crate::models::EnvironmentSummary> =
        environments.iter().map(crate::models::Environment::summary).collect();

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
            is_sample => Repository::is_sample(&repository.name),
            sample_action => crate::http::handlers::sample_repository::action_prop(),
            workflows,
            builds,
            issues,
            change_requests,
            environments,
            deployments,
            members,
            owner,
            can_write,
            can_admin,
            llm_provider => &repository.llm_provider,
            llm_base_url => &repository.llm_base_url,
            llm_model => &repository.llm_model,
            llm_api_key_set => repository.llm_api_key.is_some(),
            llm_test_ok,
            llm_test_error,
            has_ci,
            clone_url,
            default_branch,
            branches,
            mirror,
            code,
        },
    ))
}
