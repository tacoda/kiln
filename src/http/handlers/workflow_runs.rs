use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Build, BuildStatus, Repository, RepositoryPolicy, User};
use crate::support;
use crate::workflows::definition;

/// A person's hand on a manual run: the workflow file, named; the inputs,
/// carried as a JSON object. The run works the trunk.
#[laravel::input]
#[validate(authenticated)]
pub struct NewRun {
    #[validate(required, max_length(200))]
    workflow: String,
    #[validate(max_length(4000))]
    inputs: Option<String>,
}

/// Starts a manual run: the trunk tip, the workflow's inputs checked
/// against its file, and the values riding along as INPUT_* variables.
pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewRun>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;

    let branch = support::default_branch(repository.id).await?;

    let Some(sha) = support::head_sha(repository.id, &branch).await? else {
        return Err(support::refused("the trunk has no commits to run").into());
    };

    let files = support::workflow_files(repository.id, &branch).await?;

    let (_, text) = files
        .iter()
        .find(|(path, _)| path == &input.workflow)
        .ok_or_else(|| support::refused(format!("no workflow named {} on the trunk", input.workflow)))?;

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

    let build = create!(Build {
        repository: &repository,
        branch,
        sha,
        status: BuildStatus::Queued,
        trigger: "manual".to_owned(),
        inputs: Some(laravel::db::Json(serde_json::Value::Object(values.clone()))),
    })
    .await?;

    crate::jobs::start_pipeline(&build, "manual", Some(serde_json::Value::Object(values))).await?;

    Ok(redirect!(crate::http::handlers::builds::show, &build.id))
}
