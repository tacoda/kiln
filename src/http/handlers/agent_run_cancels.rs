use laravel::model::update;
use laravel::prelude::*;

use crate::events::AgentSessionAppended;
use crate::models::{AgentRun, AgentStatus, RepositoryPolicy, User};
use crate::support;

/// Cancels a running agent session (a standalone dispatched run): the run is
/// marked cancelled, and its loop — which checks the flag between LLM turns
/// and tool calls — stops cooperatively, terminating any child process it
/// spawned, so no session stays stuck running.
pub async fn store(user: Authenticated<User>, agent_run: AgentRun) -> laravel::Result<Redirect> {
    let repository = agent_run.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if agent_run.status != AgentStatus::Running {
        return Err(support::refused("this session is already finished").into());
    }

    let change_request = agent_run.change_request().first().await?;
    let build = agent_run.build().first().await?;

    let mut agent_run = agent_run;

    update!(agent_run {
        status: AgentStatus::Cancelled,
        result: Some(format!("cancelled by {}", user.name)),
        finished_at: Some(laravel::now()),
    })
    .await?;

    crate::actions::record_journey(
        &repository,
        "agent.cancelled",
        &format!("agent run #{} cancelled by {}", agent_run.id, user.name),
        change_request.as_ref(),
        build.as_ref(),
        Some(&agent_run),
        Some(&user),
    )
    .await?;

    if let Err(error) = (AgentSessionAppended {
        agent_run_id: agent_run.id,
    })
    .dispatch()
    .await
    {
        tracing::warn!(agent_run_id = agent_run.id, %error, "couldn't broadcast the session cancellation");
    }

    Ok(redirect!(crate::http::handlers::agent_runs::show, &agent_run))
}
