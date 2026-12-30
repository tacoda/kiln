use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::events::BuildUpdated;
use crate::models::{
    AgentRun, Build, BuildArtifact, BuildOutput, BuildPolicy, BuildStatus, DeployApproval, JourneyEvent, Repository,
    RepositoryPolicy, User, WorkflowPause,
};

pub async fn show(user: Authenticated<User>, build: Build) -> laravel::Result<Page> {
    user.authorize(BuildPolicy::view, &build).await?;

    let build_id = build.id;

    // A failed firing of an open change's branch can heal itself: the agent
    // works in that request's worktree and its fix re-fires the checks.
    let fixable_change_request_id = if build.status == BuildStatus::Failed {
        crate::models::ChangeRequest::query()
            .filter(
                crate::models::ChangeRequest::repository_id.eq(build.repository_id)
                    & crate::models::ChangeRequest::head_branch.eq(&build.branch)
                    & crate::models::ChangeRequest::state.eq(crate::models::ChangeRequestState::Open),
            )
            .first()
            .await?
            .map(|change_request| change_request.id)
    } else {
        None
    };

    // The sessions this run spawned: the run page reads as the timeline of
    // everything that happened, agents included. Each session carries its
    // change request when the agent filed one, so the run links both ways.
    let sessions = AgentRun::query()
        .filter(AgentRun::build_id.eq(build.id))
        .order_by(AgentRun::id.asc())
        .with(AgentRun::change_request)
        .get()
        .await?;

    let pending_deploy_jobs: Vec<String> = DeployApproval::query()
        .filter(DeployApproval::build_id.eq(build.id) & DeployApproval::decision.eq("pending"))
        .pluck(DeployApproval::job)
        .await?;

    // Every gate on this firing with its decider, so the page can show who
    // approved what, in which role, and why.
    let deploy_approvals = DeployApproval::query()
        .filter(DeployApproval::build_id.eq(build.id))
        .with(DeployApproval::approver)
        .order_by(DeployApproval::id.asc())
        .get()
        .await?;

    let repository = build.repository().first_or_fail().await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    // The journey entries underneath the firing.
    let journey = JourneyEvent::query()
        .filter(JourneyEvent::build_id.eq(build.id))
        .order_by(JourneyEvent::id.asc())
        .with(JourneyEvent::actor)
        .get()
        .await?;

    let outputs = load_outputs(build_id).await?;
    let artifacts = load_artifacts(build_id).await?;

    // A run on a sample repository marks itself and carries the checklist
    // context: the repository, plus its latest change request so the
    // edit-and-land steps link to it. Ordinary runs carry null.
    let is_sample = Repository::is_sample(&repository.name);

    let sample = if is_sample {
        let change_request_id = crate::models::ChangeRequest::query()
            .filter(crate::models::ChangeRequest::repository_id.eq(repository.id))
            .order_by(crate::models::ChangeRequest::id.desc())
            .first()
            .await?
            .map(|change_request| change_request.id);

        json!({
            "id": repository.id,
            "name": repository.name,
            "link": format!("/repositories/{}", repository.id),
            "repository_id": repository.id,
            "change_request_id": change_request_id,
        })
    } else {
        serde_json::Value::Null
    };

    Ok(inertia::render(
        "Builds/Show",
        props! {
            is_sample,
            sample,
            build => inertia::lazy(async move || load_build(build_id).await)
                .live(inertia::on(&BuildUpdated { build_id })?),
            outputs,
            artifacts,
            sessions,
            pending_deploy_jobs,
            deploy_approvals,
            fixable_change_request_id,
            can_write,
            journey,
        },
    ))
}

async fn load_outputs(build_id: u64) -> laravel::Result<Vec<BuildOutput>> {
    BuildOutput::query()
        .filter(BuildOutput::build_id.eq(build_id))
        .order_by(BuildOutput::id.asc())
        .get()
        .await
}

async fn load_artifacts(build_id: u64) -> laravel::Result<Vec<BuildArtifact>> {
    BuildArtifact::query()
        .filter(BuildArtifact::build_id.eq(build_id))
        .order_by(BuildArtifact::id.asc())
        .get()
        .await
}

/// Downloads one artifact kept by a run.
pub async fn artifact(
    user: Authenticated<User>,
    build: Build,
    build_artifact: BuildArtifact,
) -> laravel::Result<laravel::http::Response> {
    user.authorize(BuildPolicy::view, &build).await?;

    if build_artifact.build_id != build.id {
        laravel::abort!(404);
    }

    let path = crate::support::artifact_store::file_path(build.id, &build_artifact.job, &build_artifact.path);

    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|error| laravel::Error::msg(format!("couldn't read artifact {}: {error}", build_artifact.path)))?;

    let name = build_artifact
        .path
        .rsplit('/')
        .next()
        .unwrap_or(&build_artifact.path)
        .to_owned();

    Ok(laravel::http::Response::new(bytes)
        .with_header("content-type", "application/octet-stream")
        .with_header("content-disposition", format!("attachment; filename=\"{name}\"")))
}

async fn load_build(build_id: u64) -> laravel::Result<Build> {
    Build::query()
        .with(Build::steps)
        .with(Build::repository)
        .find_or_fail(build_id)
        .await
}

/// Re-runs a firing: a new firing for the same branch, commit, trigger, and
/// inputs — the same question asked again of the same commit.
pub async fn re_run(user: Authenticated<User>, build: Build) -> laravel::Result<Redirect> {
    let repository = build.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    repository.ensure_writable()?;

    let inputs = build.inputs.clone().map(|laravel::db::Json(inputs)| inputs);

    if let Some(path) = &build.workflow_path {
        // A re-run is a new manual start: a paused workflow refuses it with
        // the reason rather than silently starting nothing.
        if WorkflowPause::is_paused(repository.id, path).await? {
            return Err(crate::support::refused(format!(
                "{path} is paused — resume it on its workflow page to run it again"
            ))
            .into());
        }

        let runs = crate::jobs::start_runs(
            repository.id,
            &build.branch,
            &build.sha,
            &build.trigger,
            inputs,
            Some(path),
            true,
        )
        .await?;

        let Some(build_id) = runs.first() else {
            return Err(crate::support::refused("the workflow did not start a run").into());
        };

        return Ok(redirect!(crate::http::handlers::builds::show, build_id));
    }

    let rerun = create!(Build {
        repository: &repository,
        branch: build.branch.clone(),
        sha: build.sha.clone(),
        status: BuildStatus::Queued,
        trigger: build.trigger.clone(),
        workflow_path: None,
        workflow_name: None,
        inputs: build.inputs.clone(),
    })
    .await?;

    crate::jobs::start_legacy_run(&rerun, repository.commands.0.clone(), inputs).await?;

    Ok(redirect!(crate::http::handlers::builds::show, &rerun.id))
}
