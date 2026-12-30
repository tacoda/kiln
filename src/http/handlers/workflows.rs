use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::workflow_builder::WorkflowPathParams;
use crate::models::{Build, Repository, RepositoryPolicy, User, WorkflowPause};
use crate::support;
use crate::workflows::definition;

/// Runs per page on the workflow page's run list.
const PER_PAGE: u64 = 20;

/// The workflow's home page, deep-linkable by its file path: the parsed
/// definition summary (or the loud parse error with the file named), the
/// latest run with a link, and the runs of this workflow only — sha,
/// branch, trigger, status, time — capped and paginated, each linking to
/// its run. Manual workflows carry the Run form here; the pause state shows
/// as a badge with the pause/resume control for writers.
pub async fn show(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<WorkflowPathParams>,
) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    let default_branch = support::default_branch(repository.id).await?;

    let files = support::workflow_files(repository.id, &default_branch).await?;

    let Some((_, text)) = files.iter().find(|(path, _)| path == &params.path) else {
        return Err(laravel::abort(404));
    };

    let path = params.path.clone();

    // The card-shaped summary, the same shape the repo Workflows tab sends,
    // so the Run form and the badges render identically in both places.
    let (workflow, workflow_summary, parse_error) = match definition::parse(&path, text) {
        Ok(parsed) => (
            json!({
                "path": path,
                "name": parsed.name,
                "triggers": parsed
                    .trigger
                    .named()
                    .iter()
                    .map(|(trigger, _)| trigger.clone())
                    .collect::<Vec<_>>(),
                "manual": parsed.manual(),
                "inputs": parsed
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
                "error": serde_json::Value::Null,
            }),
            Some(definition_summary(&parsed, &path)),
            None,
        ),
        Err(error) => (
            json!({
                "path": path,
                "name": serde_json::Value::Null,
                "triggers": Vec::<String>::new(),
                "manual": false,
                "inputs": Vec::<serde_json::Value>::new(),
                "error": error.to_string(),
            }),
            None,
            Some(error.to_string()),
        ),
    };

    // The pause state, with who paused it and when, for the badge.
    let pause = WorkflowPause::query()
        .filter(WorkflowPause::repository_id.eq(repository.id) & WorkflowPause::path.eq(&path))
        .with(WorkflowPause::actor)
        .first()
        .await?;

    let paused = pause
        .as_ref()
        .map(|pause| {
            json!({
                "paused_at": pause.paused_at,
                "paused_by": pause.actor.as_ref().map(|actor| json!({ "id": actor.id, "name": actor.name })),
            })
        })
        .unwrap_or(serde_json::Value::Null);

    // Every run of this workflow file, newest first, capped and paginated;
    // each row links to its run page.
    let runs = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(&path))
        .order_by(Build::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|build| {
            json!({
                "id": build.id,
                "sha": build.sha,
                "branch": build.branch,
                "trigger": build.trigger,
                "status": build.status,
                "created_at": build.created_at,
            })
        });

    // The latest run of this workflow, for the status line at the top.
    let last_run = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::workflow_path.eq(&path))
        .order_by(Build::id.desc())
        .first()
        .await?
        .map(|build| {
            json!({
                "id": build.id,
                "status": build.status,
                "trigger": build.trigger,
                "created_at": build.created_at,
            })
        });

    // The branch picker for the Run form reads the same summaries as the
    // repository page's Branches tab.
    let branches = crate::http::handlers::branches::summaries(&repository).await?;

    Ok(inertia::render(
        "Workflows/Show",
        props! {
            repository,
            path,
            workflow,
            definition => workflow_summary,
            parse_error,
            paused,
            can_write,
            last_run,
            runs,
            branches,
            default_branch,
        },
    ))
}

/// The full parsed definition as the page renders it: name, path, triggers
/// with their branches/cron options, the inputs form, the jobs/steps tree,
/// the concurrency group, and the review policy when present.
fn definition_summary(workflow: &definition::WorkflowFile, path: &str) -> serde_json::Value {
    json!({
        "name": workflow.name,
        "path": path,
        "triggers": workflow
            .trigger
            .named()
            .iter()
            .map(|(trigger, options)| json!({
                "trigger": trigger,
                "branches": options.and_then(|options| options.branches.clone()),
                "cron": options.and_then(|options| options.cron.clone()),
            }))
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
        "jobs": workflow.jobs,
        "concurrency": workflow.concurrency,
        "review": workflow.review,
    })
}
