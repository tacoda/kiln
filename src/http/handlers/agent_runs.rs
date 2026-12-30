use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::events::AgentSessionAppended;
use crate::models::RepositoryPolicy;

use crate::config::llm::Llm;
use crate::models::{AgentRun, AgentStatus, Build, Membership, User};

#[laravel::query]
pub struct SessionsQuery {
    repository_id: Option<u64>,
    status: Option<String>,
}

/// The log house's sessions: every agent session in the repositories the
/// viewer can read, newest first.
pub async fn index(user: Authenticated<User>, query: Query<SessionsQuery>) -> laravel::Result<Page> {
    let member_ids: Vec<u64> = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::repository_id)
        .await?;

    let owned_ids: Vec<u64> = crate::models::Repository::query()
        .filter(crate::models::Repository::user_id.eq(user.id))
        .pluck(crate::models::Repository::id)
        .await?;

    let mut repository_ids = owned_ids;

    repository_ids.extend(member_ids);

    let mut sessions = AgentRun::query()
        .filter(AgentRun::repository_id.is_in(repository_ids))
        .order_by(AgentRun::id.desc())
        .limit(50)
        .with(AgentRun::repository)
        .with(AgentRun::user)
        .with(AgentRun::build)
        .with(AgentRun::change_request);

    if let Some(repository_id) = query.repository_id {
        sessions = sessions.filter(AgentRun::repository_id.eq(repository_id));
    }

    if let Some(status) = &query.status {
        let status = match status.as_str() {
            "running" => AgentStatus::Running,
            "succeeded" => AgentStatus::Succeeded,
            "failed" => AgentStatus::Failed,
            "cancelled" => AgentStatus::Cancelled,
            other => laravel::abort!(400, "unknown session status {other:?}"),
        };

        sessions = sessions.filter(AgentRun::status.eq(status));
    }

    let sessions = sessions.get().await?;

    Ok(inertia::render(
        "AgentRuns/Index",
        props! {
            sessions,
            repository_id => query.repository_id,
            status => query.status.clone(),
        },
    ))
}

/// Dispatches an agent onto a build's working directory.
pub async fn store(
    user: Authenticated<User>,
    build: Build,
    llm: Section<Llm>,
    Valid(input): Valid<NewAgentRun>,
) -> laravel::Result<Redirect> {
    let repository = build.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let agent_run = actions::dispatch_agent(&user, &repository, &input.prompt, Some(&build), None, llm).await?;

    Ok(redirect!(crate::http::handlers::agent_runs::show, &agent_run))
}

pub async fn show(user: Authenticated<User>, agent_run: AgentRun) -> laravel::Result<Page> {
    let repository = agent_run.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await?;

    let agent_run_id = agent_run.id;
    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    Ok(inertia::render(
        "AgentRuns/Show",
        props! {
            agent_run => inertia::lazy(async move || load_agent_run(agent_run_id).await)
                .live(inertia::on(&AgentSessionAppended { agent_run_id })?),
            can_write,
        },
    ))
}

async fn load_agent_run(agent_run_id: u64) -> laravel::Result<AgentRun> {
    AgentRun::query()
        .with(AgentRun::session_lines)
        .with(AgentRun::repository)
        .with(AgentRun::user)
        .with(AgentRun::build)
        .with(AgentRun::change_request)
        .find_or_fail(agent_run_id)
        .await
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewAgentRun {
    #[validate(required, max_length(2000))]
    pub prompt: String,
}
