use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{AgentRun, Build, BuildPolicy, ChangeRequest, RepositoryPolicy, User};

pub fn routes(channel: &mut Channels) {
    channel.private("builds.{build}", build);
    channel.private("console.{change_request}", console);
    channel.private("agent-runs.{agent_run}", agent_run);
}

async fn build(build: Build, user: Authenticated<User>) -> laravel::Result<bool> {
    user.authorize(BuildPolicy::view, &build).await?;

    Ok(true)
}

async fn console(change_request: ChangeRequest, user: Authenticated<User>) -> laravel::Result<bool> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await?;

    Ok(true)
}

async fn agent_run(agent_run: AgentRun, user: Authenticated<User>) -> laravel::Result<bool> {
    let repository = agent_run.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await?;

    Ok(true)
}
