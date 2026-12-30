use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Repository, RepositoryPolicy, User, WorkflowPause};
use crate::support;
use crate::workflows::definition;

/// A person's hand on a manual run: the workflow file, named; the target
/// branch (defaulting to the repository's default branch); the inputs, carried
/// as a JSON object. The run works the chosen branch's tip.
#[laravel::input]
#[validate(authenticated)]
pub struct NewRun {
    #[validate(required, max_length(200))]
    workflow: String,
    /// The branch to run on; empty means the repository's default branch.
    #[validate(max_length(255))]
    branch: Option<String>,
    #[validate(max_length(4000))]
    inputs: Option<String>,
}

/// Starts a manual run on a chosen branch: the branch's tip, the workflow's
/// inputs checked against its file, and the values riding along as INPUT_*
/// variables. Write members only; schedules keep firing on the default
/// branch.
pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewRun>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let default_branch = support::default_branch(repository.id).await?;

    let branch = input
        .branch
        .as_deref()
        .map(str::trim)
        .filter(|branch| !branch.is_empty())
        .unwrap_or(&default_branch)
        .to_owned();

    if !support::branch_exists(repository.id, &branch).await? {
        return Err(support::refused(format!(
            "the branch '{branch}' does not exist — pick an existing branch"
        ))
        .into());
    }

    let Some(sha) = support::head_sha(repository.id, &branch).await? else {
        return Err(support::refused(format!("the branch '{branch}' has no commits to run")).into());
    };

    let files = support::workflow_files(repository.id, &branch).await?;

    let (_, text) = files
        .iter()
        .find(|(path, _)| path == &input.workflow)
        .ok_or_else(|| support::refused(format!("no workflow named {} on {branch}", input.workflow)))?;

    // A paused workflow refuses a manual run with the reason, instead of
    // silently starting nothing.
    if WorkflowPause::is_paused(repository.id, &input.workflow).await? {
        return Err(support::refused(format!(
            "{} is paused — resume it on its workflow page to run it by hand",
            input.workflow
        ))
        .into());
    }

    let workflow = definition::parse(&input.workflow, text)?;

    if !workflow.manual() {
        return Err(support::refused(format!(
            "{} doesn't run by hand — its triggers don't include manual",
            input.workflow
        ))
        .into());
    }

    let provided = match input.inputs.as_deref() {
        None | Some("") => serde_json::Map::new(),
        Some(json) => match serde_json::from_str::<serde_json::Value>(json) {
            Ok(serde_json::Value::Object(map)) => map,
            Ok(_) => return Err(support::refused("the inputs must be a JSON object").into()),
            Err(error) => return Err(support::refused(format!("the inputs aren't valid JSON: {error}")).into()),
        },
    };

    workflow.validate_inputs(&provided).map_err(support::refused)?;

    // Declared defaults ride along when the person left them out.
    let mut values = provided;

    for (name, declared) in &workflow.inputs {
        if !values.contains_key(name)
            && let Some(default) = &declared.default
        {
            values.insert(name.clone(), default.clone());
        }
    }

    let runs = crate::jobs::start_runs(
        repository.id,
        &branch,
        &sha,
        "manual",
        Some(serde_json::Value::Object(values)),
        Some(&input.workflow),
        true,
    )
    .await?;

    let Some(build_id) = runs.first() else {
        return Err(support::refused("the workflow did not start a run").into());
    };

    Ok(redirect!(crate::http::handlers::builds::show, build_id))
}
