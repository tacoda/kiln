use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::queue::job;

use crate::features;
use crate::models::{Build, BuildStatus, ChangeRequest, ChangeRequestState, Mirror, Repository, WorkflowPause};
use crate::support;
use crate::workflows::{BuildPipeline, SyncMirror, definition};

/// Starts runs for the branches a push updated. The git receive-pack handler
/// threads the updated refs in as `branches`; push any branch and the
/// `on.push` workflows whose `branches` filter matches fire for that branch
/// (and only the pushed branches, not unrelated ones). A pushed branch that
/// is an open change request's head also fires `change_request` workflows,
/// whatever the branch is named. No duplicate runs at the same sha (the
/// existing guard).
///
/// A direct dispatch with an empty `branches` (tests, re-drives) falls back to
/// the default branch plus every open change request's head branch.
#[derive(Queueable)]
pub struct AfterPush {
    pub repository_id: u64,
    pub branches: Vec<String>,
}

#[job]
impl AfterPush {
    async fn handle(self) -> laravel::Result<()> {
        let repository_id = self.repository_id;

        let open_heads: std::collections::HashSet<String> = ChangeRequest::query()
            .filter(ChangeRequest::repository_id.eq(repository_id) & ChangeRequest::state.eq(ChangeRequestState::Open))
            .get()
            .await?
            .into_iter()
            .map(|change_request| change_request.head_branch)
            .collect();

        let mut branches = self.branches;

        if branches.is_empty() {
            branches.push(support::default_branch(repository_id).await?);

            for head in &open_heads {
                branches.push(head.clone());
            }
        }

        branches.sort();
        branches.dedup();

        for branch in branches {
            let Some(sha) = support::head_sha(repository_id, &branch).await? else {
                continue;
            };

            // An open change request's head branch fires `change_request`
            // workflows regardless of the branch's name, and the same push also
            // fires `on.push` workflows — both as declared, with no duplicate
            // run at the same sha. change_request is listed first so a
            // workflow declaring both records the change-request firing.
            let triggers: Vec<&str> = if open_heads.contains(&branch) {
                vec!["change_request", "push"]
            } else {
                vec!["push"]
            };

            start_runs_multi(repository_id, &branch, &sha, &triggers, None, None, false).await?;
        }

        // Every push is also a chance to catch the mirror up.
        if let Some(mirror) = Mirror::query()
            .filter(Mirror::repository_id.eq(repository_id) & Mirror::enabled.eq(true))
            .first()
            .await?
        {
            SyncMirror { mirror_id: mirror.id }.start().await?;
        }

        Ok(())
    }
}

/// Starts one run per matching workflow file (or exactly `only_path` when
/// named). `force` skips the "a run already exists at this tip" guard, for a
/// schedule, a manual run, or a re-run.
/// Starts one run per matching workflow file for a single firing kind. See
/// [`start_runs_multi`] for firing several kinds at once.
pub async fn start_runs(
    repository_id: u64,
    branch: &str,
    sha: &str,
    trigger: &str,
    inputs: Option<serde_json::Value>,
    only_path: Option<&str>,
    force: bool,
) -> laravel::Result<Vec<u64>> {
    start_runs_multi(repository_id, branch, sha, &[trigger], inputs, only_path, force).await
}

/// Starts one run per matching workflow file for the given firing kinds (for
/// example `["change_request", "push"]` on an open request's head branch). A
/// workflow that matches more than one kind records the first matching kind,
/// and the duplicate guard keeps one run per file at the same sha. `force`
/// skips the "a run already exists at this tip" guard, for a schedule, a manual
/// run, or a re-run.
pub async fn start_runs_multi(
    repository_id: u64,
    branch: &str,
    sha: &str,
    triggers: &[&str],
    inputs: Option<serde_json::Value>,
    only_path: Option<&str>,
    force: bool,
) -> laravel::Result<Vec<u64>> {
    let repository = Repository::find_or_fail(repository_id).await?;

    let files = support::workflow_files(repository_id, branch).await?;

    let mut runs = Vec::new();

    if let Some(path) = only_path {
        let Some((path, text)) = files.iter().find(|(candidate, _)| candidate == path) else {
            return Err(support::refused(format!("no workflow named {path} on {branch}")).into());
        };

        // A paused workflow never starts: the schedule tick skips it the
        // same way the push loop below does — not an error, just no run.
        if WorkflowPause::is_paused(repository_id, path).await? {
            return Ok(runs);
        }

        let workflow = definition::parse(path, text).map_err(|error| support::refused(error.to_string()))?;

        if !force && exists_run(repository_id, branch, sha, Some(path)).await? {
            return Ok(runs);
        }

        let group = workflow.concurrency();

        let build = create_run(
            &repository,
            branch,
            sha,
            triggers.first().copied().unwrap_or("manual"),
            inputs.clone(),
            WorkflowRun {
                path: Some(path.as_str()),
                name: workflow.name.clone(),
                concurrency_group: group,
            },
        )
        .await?;

        crate::actions::concurrency::start_if_free(&build).await?;

        runs.push(build.id);

        return Ok(runs);
    }

    for (path, text) in &files {
        // A paused workflow is skipped by push and change-request firings:
        // no run, not an error. Manual runs are refused earlier, with the
        // explanation, so the person knows why.
        if WorkflowPause::is_paused(repository_id, path).await? {
            continue;
        }

        match definition::parse(path, text) {
            Ok(workflow) => {
                let Some(trigger) = triggers.iter().find(|trigger| workflow.fires(trigger, branch)) else {
                    continue;
                };

                if !force && exists_run(repository_id, branch, sha, Some(path)).await? {
                    continue;
                }

                let group = workflow.concurrency();

                let build = create_run(
                    &repository,
                    branch,
                    sha,
                    trigger,
                    inputs.clone(),
                    WorkflowRun {
                        path: Some(path.as_str()),
                        name: workflow.name.clone(),
                        concurrency_group: group,
                    },
                )
                .await?;

                crate::actions::concurrency::start_if_free(&build).await?;

                runs.push(build.id);
            }
            Err(error) => {
                // A broken workflow file fails its own run loudly, with the
                // file named; the other files still run.
                if !force && exists_run(repository_id, branch, sha, Some(path)).await? {
                    continue;
                }

                let build = create_run(
                    &repository,
                    branch,
                    sha,
                    triggers.first().copied().unwrap_or("push"),
                    inputs.clone(),
                    WorkflowRun {
                        path: Some(path.as_str()),
                        name: None,
                        concurrency_group: None,
                    },
                )
                .await?;

                fail_build(&build, format!("{path}: {error}")).await?;

                runs.push(build.id);
            }
        }
    }

    if runs.is_empty()
        && !repository.commands.0.is_empty()
        && (force || !exists_run(repository_id, branch, sha, None).await?)
    {
        let build = create_run(
            &repository,
            branch,
            sha,
            triggers.first().copied().unwrap_or("push"),
            inputs.clone(),
            WorkflowRun {
                path: None,
                name: None,
                concurrency_group: None,
            },
        )
        .await?;

        crate::actions::concurrency::start_if_free(&build).await?;

        runs.push(build.id);
    }

    Ok(runs)
}

struct WorkflowRun<'a> {
    path: Option<&'a str>,
    name: Option<String>,
    concurrency_group: Option<String>,
}

async fn create_run(
    repository: &Repository,
    branch: &str,
    sha: &str,
    trigger: &str,
    inputs: Option<serde_json::Value>,
    workflow: WorkflowRun<'_>,
) -> laravel::Result<Build> {
    create!(Build {
        repository: repository,
        branch: branch.to_owned(),
        sha: sha.to_owned(),
        status: BuildStatus::Queued,
        trigger: trigger.to_owned(),
        workflow_path: workflow.path.map(str::to_owned),
        workflow_name: workflow.name,
        concurrency_group: workflow.concurrency_group,
        inputs: inputs.map(laravel::db::Json),
    })
    .await
}

/// Launches an existing build from its recorded workflow path, or from the
/// legacy commands when it has none. Used when a concurrency group frees up.
pub async fn launch_build(build: &Build) -> laravel::Result<()> {
    let repository = build.repository().first_or_fail().await?;

    let inputs = build.inputs.clone().map(|laravel::db::Json(value)| value);

    if let Some(path) = &build.workflow_path {
        let files = support::workflow_files(repository.id, &build.branch).await?;

        let Some((_, text)) = files.iter().find(|(candidate, _)| candidate == path) else {
            fail_build(build, format!("no workflow named {path} on {}", build.branch)).await?;

            return Ok(());
        };

        let workflow = match definition::parse(path, text) {
            Ok(workflow) => workflow,
            Err(error) => {
                fail_build(build, format!("{path}: {error}")).await?;

                return Ok(());
            }
        };

        start_run(build, workflow, inputs).await
    } else {
        start_legacy_run(build, repository.commands.0.clone(), inputs).await
    }
}

/// Starts one parsed workflow's run. A workflow with no jobs fails its own
/// run instead of leaving a queued build behind.
pub async fn start_run(
    build: &Build,
    workflow: definition::WorkflowFile,
    inputs: Option<serde_json::Value>,
) -> laravel::Result<()> {
    let repository = build.repository().first_or_fail().await?;

    // Deploy jobs (an `environment:` gate) run only on the default branch.
    let is_default_branch = build.branch == support::default_branch(repository.id).await?;

    let jobs = workflow.into_job_plans(is_default_branch)?;

    if jobs.is_empty() {
        fail_build(build, "the workflow declares no jobs".to_owned()).await?;

        return Ok(());
    }

    start_build(build, Vec::new(), jobs, inputs).await
}

/// Starts a legacy command run: the repository's `commands` JSON, used only
/// when no workflow file matches the trigger.
pub async fn start_legacy_run(
    build: &Build,
    commands: Vec<String>,
    inputs: Option<serde_json::Value>,
) -> laravel::Result<()> {
    if commands.is_empty() {
        fail_build(build, "no checks are declared for this repository".to_owned()).await?;

        return Ok(());
    }

    start_build(build, commands, Vec::new(), inputs).await
}

async fn start_build(
    build: &Build,
    commands: Vec<String>,
    jobs: Vec<definition::JobPlan>,
    inputs: Option<serde_json::Value>,
) -> laravel::Result<()> {
    let repository = build.repository().first_or_fail().await?;

    let owner = repository.user().first_or_fail().await?;

    let runner_limit = if owner.features().active(features::beta_runners).await? {
        8
    } else {
        4
    };

    let verbose_logs = owner.features().active(features::verbose_logs).await?;

    BuildPipeline {
        build_id: build.id,
        commands,
        jobs,
        runner_limit,
        verbose_logs,
        inputs,
    }
    .start()
    .unique(format!("builds.{}", build.id))
    .await?;

    Ok(())
}

async fn fail_build(build: &Build, message: String) -> laravel::Result<()> {
    let mut build = build.clone();

    update!(build {
        status: BuildStatus::Failed,
        finished_at: Some(laravel::now()),
    })
    .await?;

    create!(crate::models::BuildStep {
        build: &build,
        name: "load workflow",
        status: crate::models::StepStatus::Failed,
        output: Some(message),
        started_at: Some(laravel::now()),
        finished_at: Some(laravel::now()),
    })
    .await?;

    crate::actions::concurrency::release_and_start_next(&build).await?;

    Ok(())
}

async fn exists_run(repository_id: u64, branch: &str, sha: &str, workflow_path: Option<&str>) -> laravel::Result<bool> {
    let builds = Build::query()
        .filter(Build::repository_id.eq(repository_id) & Build::branch.eq(branch) & Build::sha.eq(sha))
        .get()
        .await?;

    Ok(builds
        .iter()
        .any(|build| build.workflow_path.as_deref() == workflow_path))
}
