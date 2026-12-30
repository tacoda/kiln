use laravel::config::Section;
use laravel::prelude::*;

use crate::actions::dispatch_agent;
use crate::config::llm::Llm;
use crate::models::{
    Build, BuildStatus, BuildStep, ChangeRequest, ChangeRequestState, RepositoryPolicy, StepStatus, User,
};

/// Hands a failed firing to an agent. The failing steps' logs become the
/// prompt, and the run works in the open change request's worktree, so its
/// fix lands as commits that re-fire the checks automatically.
pub async fn store(user: Authenticated<User>, build: Build, llm: Section<Llm>) -> laravel::Result<Redirect> {
    let repository = build.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if build.status != BuildStatus::Failed {
        return Err(crate::support::refused("this firing already passed; there is nothing to heal").into());
    }

    let change_request = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.eq(build.repository_id)
                & ChangeRequest::head_branch.eq(&build.branch)
                & ChangeRequest::state.eq(ChangeRequestState::Open),
        )
        .first()
        .await?;

    let Some(change_request) = change_request else {
        return Err(crate::support::refused(format!(
            "no open change request on {} — a default-branch failure needs an issue, not a worktree",
            build.branch
        ))
        .into());
    };

    let failures = BuildStep::query()
        .filter(BuildStep::build_id.eq(build.id) & BuildStep::status.eq(StepStatus::Failed))
        .get()
        .await?;

    let mut prompt = format!(
        "firing #{} failed on branch {}. Fix the failing steps in this worktree and commit the fix — \
the commit fires the checks again. The failing steps:\n",
        build.id, build.branch
    );

    for failure in &failures {
        let output = failure
            .output
            .as_deref()
            .unwrap_or("(no output recorded)")
            .chars()
            .take(2000)
            .collect::<String>();

        prompt.push_str(&format!("\n- {}:\n{output}\n", failure.name));
    }

    let agent_run = dispatch_agent(&user, &repository, &prompt, Some(&build), Some(&change_request), llm).await?;

    Ok(redirect!(crate::http::handlers::agent_runs::show, &agent_run))
}
