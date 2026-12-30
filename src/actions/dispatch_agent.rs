use laravel::config::Section;
use laravel::model::create;

use crate::config::llm::Llm;
use crate::models::{AgentRun, AgentStatus, Build, ChangeRequest, Repository, User};
use crate::services;
use crate::workflows::AgentSession;

/// Dispatches an agent onto a build or a change request. The run records where
/// it was sent, and its session starts on the queue.
pub async fn dispatch_agent(
    user: &User,
    repository: &Repository,
    prompt: &str,
    build: Option<&Build>,
    change_request: Option<&ChangeRequest>,
    llm: Section<Llm>,
) -> laravel::Result<AgentRun> {
    // The repository's own provider wins when one is connected; otherwise
    // the dispatcher's credential (then the environment) is the fallback.
    let Some(credentials) = services::llm::resolve_for_repository(repository, user, llm) else {
        return Err(crate::support::refused(
            "no LLM provider connected: add one on the settings page or set ANTHROPIC_API_KEY",
        )
        .into());
    };

    let agent_run = create!(AgentRun {
        user,
        repository,
        build_id: build.map(|build| build.id),
        change_request_id: change_request.map(|change_request| change_request.id),
        provider: "anthropic",
        model: credentials.model,
        prompt: prompt.to_owned(),
        status: AgentStatus::Running,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    AgentSession {
        agent_run_id: agent_run.id,
    }
    .start()
    .await?;

    crate::actions::record_journey(
        repository,
        "agent.dispatched",
        &format!(
            "agent run #{} dispatched: {}",
            agent_run.id,
            prompt.chars().take(120).collect::<String>()
        ),
        change_request,
        build,
        Some(&agent_run),
        Some(user),
    )
    .await?;

    Ok(agent_run)
}
