use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{JourneyEvent, KIND_GROUPS, Repository, RepositoryPolicy, User};

/// Events per page on the History tab.
const PER_PAGE: u64 = 50;

#[laravel::query]
pub struct HistoryQuery {
    #[validate(one_of("changes", "runs", "issues", "agents", "reviews", "deploys", "admin"))]
    kind: Option<String>,
    actor: Option<String>,
    page: Option<u64>,
}

/// The repository's History tab: every journey event, newest first, 50 per
/// page. The kind group, actor and page all live in the URL, so every view is
/// a deep link. Anyone who can view the repository can read its history.
pub async fn index(
    user: Authenticated<User>,
    repository: Repository,
    query: Query<HistoryQuery>,
) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let mut events = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id))
        .order_by(JourneyEvent::id.desc())
        .with(JourneyEvent::actor)
        .with(JourneyEvent::change_request)
        .with(JourneyEvent::build)
        .with(JourneyEvent::agent_run)
        .with(JourneyEvent::issue);

    if let Some(kind) = &query.kind {
        let prefixes = KIND_GROUPS
            .iter()
            .find(|(group, _, _)| group == kind)
            .map(|(_, _, prefixes)| *prefixes)
            .unwrap_or(&[]);

        let mut condition = JourneyEvent::kind.starts_with(prefixes[0]);

        for prefix in &prefixes[1..] {
            condition |= JourneyEvent::kind.starts_with(prefix);
        }

        events = events.filter(condition);
    }

    let actor_filter = match query.actor.as_deref() {
        None => None,
        Some("system") => Some(JourneyEvent::user_id.is_null()),
        Some(other) => match other.parse::<u64>() {
            Ok(id) => Some(JourneyEvent::user_id.eq(id)),
            Err(_) => laravel::abort!(400, "unknown actor {other:?}"),
        },
    };

    let events = events
        .filter(actor_filter)
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|event| {
            let actor = event.actor.as_ref().map(|user| json!({ "id": user.id, "name": user.name }));

            json!({
                "id": event.id,
                "kind": event.kind,
                "group": JourneyEvent::group_of(&event.kind),
                "summary": event.summary,
                "actor": actor,
                "created_at": event.created_at,
                "links": {
                    "change_request": event.change_request_id.map(|id| json!({ "id": id, "href": format!("/change-requests/{id}") })),
                    "build": event.build_id.map(|id| json!({ "id": id, "href": format!("/builds/{id}") })),
                    "agent_run": event.agent_run_id.map(|id| json!({ "id": id, "href": format!("/agent-runs/{id}") })),
                    "issue": event.issue_id.map(|id| json!({ "id": id, "href": format!("/issues/{id}") })),
                },
            })
        });

    // The actors the filter can name: everyone with an event in this
    // repository, plus "system" for events with no actor.
    let mut actor_ids: Vec<u64> = JourneyEvent::query()
        .filter(JourneyEvent::repository_id.eq(repository.id) & JourneyEvent::user_id.is_not_null())
        .pluck(JourneyEvent::user_id)
        .await?
        .into_iter()
        .flatten()
        .collect();

    actor_ids.sort_unstable();
    actor_ids.dedup();

    let mut actors = vec![json!({ "id": "system", "name": "system" })];

    for id in actor_ids {
        if let Some(person) = User::find(id).await? {
            actors.push(json!({ "id": person.id, "name": person.name }));
        }
    }

    let kind_groups: Vec<_> = KIND_GROUPS
        .iter()
        .map(|(key, label, _)| json!({ "key": key, "label": label }))
        .collect();

    Ok(inertia::render(
        "Repositories/History",
        props! {
            repository,
            events,
            kind_groups,
            actors,
            filters => json!({ "kind": query.kind, "actor": query.actor }),
        },
    ))
}
