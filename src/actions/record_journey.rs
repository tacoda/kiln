use laravel::model::create;

use crate::models::{AgentRun, Build, ChangeRequest, JourneyEvent, Repository, User};

/// Appends one entry to a repository's journey log. Everything kiln does to a
/// change lands here as it happens.
pub async fn record_journey(
    repository: &Repository,
    kind: &str,
    summary: &str,
    change_request: Option<&ChangeRequest>,
    build: Option<&Build>,
    agent_run: Option<&AgentRun>,
    actor: Option<&User>,
) -> laravel::Result<JourneyEvent> {
    create!(JourneyEvent {
        repository,
        change_request_id: change_request.map(|cr| cr.id),
        build_id: build.map(|b| b.id),
        agent_run_id: agent_run.map(|r| r.id),
        user_id: actor.map(|u| u.id),
        kind: kind.to_owned(),
        summary: summary.to_owned(),
    })
    .await
}
