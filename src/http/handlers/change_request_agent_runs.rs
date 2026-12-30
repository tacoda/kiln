use laravel::config::Section;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::actions;
use crate::http::handlers::agent_runs::NewAgentRun;
use crate::models::{ChangeRequest, RepositoryPolicy, User};

use crate::config::llm::Llm;

/// Hands a change request off to an agent: the run works in the request's
/// worktree, so its commits land on the change branch and the discussion and
/// firings follow on the same page.
pub async fn store(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    llm: Section<Llm>,
    Valid(input): Valid<NewAgentRun>,
) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let agent_run =
        actions::dispatch_agent(&user, &repository, &input.prompt, None, Some(&change_request), llm).await?;

    Ok(redirect!(crate::http::handlers::agent_runs::show, &agent_run))
}
