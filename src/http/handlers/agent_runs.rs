use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::events::AgentSessionAppended;
use crate::models::RepositoryPolicy;

use crate::config::llm::Llm;
use crate::models::{AgentRun, Build, User};

/// Dispatches an agent onto a build's working directory.
pub async fn store(
    user: Authenticated<User>,
    build: Build,
    llm: Section<Llm>,
    Valid(input): Valid<NewAgentRun>,
) -> laravel::Result<Redirect> {
    let repository = build.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    let agent_run = actions::dispatch_agent(&user, &repository, &input.prompt, Some(&build), None, llm).await?;

    Ok(redirect!(crate::http::handlers::agent_runs::show, &agent_run))
}

pub async fn show(user: Authenticated<User>, agent_run: AgentRun) -> laravel::Result<Page> {
    let repository = agent_run.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await?;

    let agent_run_id = agent_run.id;

    Ok(inertia::render(
        "AgentRuns/Show",
        props! {
            agent_run => inertia::lazy(async move || load_agent_run(agent_run_id).await)
                .live(inertia::on(&AgentSessionAppended { agent_run_id })?),
        },
    ))
}

async fn load_agent_run(agent_run_id: u64) -> laravel::Result<AgentRun> {
    AgentRun::query()
        .with(AgentRun::session_lines)
        .with(AgentRun::repository)
        .with(AgentRun::user)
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
