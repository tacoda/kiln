use laravel::db::FromRow;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Membership, Repository, User};

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
}

/// One hit in a session transcript: the session it belongs to and what it
/// said around the match.
#[derive(Clone, Serialize, FromRow)]
pub struct SessionHit {
    pub agent_run_id: u64,
    pub prompt: String,
    pub excerpt: String,
    pub repository: String,
}

/// One hit in a firing's logs: the firing it belongs to and the line that
/// matched.
#[derive(Clone, Serialize, FromRow)]
pub struct LogHit {
    pub build_id: u64,
    pub name: String,
    pub excerpt: String,
    pub repository: String,
}

/// One hit in the console: the command and its output, attached to the
/// change request it ran in.
#[derive(Clone, Serialize, FromRow)]
pub struct ConsoleHit {
    pub console_run_id: u64,
    pub change_request_id: u64,
    pub command: String,
    pub excerpt: String,
    pub repository: String,
}

/// The repositories whose logs the viewer may search: owned plus
/// memberships.
async fn readable_repositories(user: &User) -> laravel::Result<Vec<u64>> {
    let member_ids: Vec<u64> = Membership::query()
        .filter(Membership::user_id.eq(user.id))
        .pluck(Membership::repository_id)
        .await?;

    let owned_ids: Vec<u64> = Repository::query()
        .filter(Repository::user_id.eq(user.id))
        .pluck(Repository::id)
        .await?;

    let mut ids = owned_ids;

    ids.extend(member_ids);

    Ok(ids)
}

/// The log house's search: one box over agent transcripts and firing logs,
/// reaching only the repositories the viewer can read.
pub async fn show(user: Authenticated<User>, query: Query<SearchQuery>) -> laravel::Result<Page> {
    let q = query.q.clone().unwrap_or_default();

    let repository_ids = readable_repositories(&user).await?;

    let needle = format!("%{}%", q.trim().replace('%', ""));

    if needle == "%%" || repository_ids.is_empty() {
        return Ok(inertia::render(
            "Search",
            props! {
                q => query.q.clone(),
                session_hits => Vec::<SessionHit>::new(),
                log_hits => Vec::<LogHit>::new(),
                console_hits => Vec::<ConsoleHit>::new(),
            },
        ));
    }

    let session_hits: Vec<SessionHit> = laravel::db::query!(
        r#"
        SELECT l.agent_run_id, r.prompt, left(l.content, 240) AS excerpt, rep.name AS repository
        FROM agent_session_lines l
        JOIN agent_runs r ON r.id = l.agent_run_id
        JOIN repositories rep ON rep.id = r.repository_id
        WHERE r.repository_id IN ({...repository_ids})
          AND l.content ILIKE {needle}
        ORDER BY l.agent_run_id DESC, l.sequence ASC
        LIMIT 20
        "#,
    )
    .select_as::<SessionHit>()
    .await?;

    let log_hits: Vec<LogHit> = laravel::db::query!(
        r#"
        SELECT s.build_id, s.name, left(s.output, 240) AS excerpt, rep.name AS repository
        FROM build_steps s
        JOIN builds b ON b.id = s.build_id
        JOIN repositories rep ON rep.id = b.repository_id
        WHERE b.repository_id IN ({...repository_ids})
          AND s.output ILIKE {needle}
        ORDER BY s.build_id DESC, s.id ASC
        LIMIT 20
        "#,
    )
    .select_as::<LogHit>()
    .await?;

    let console_hits: Vec<ConsoleHit> = laravel::db::query!(
        r#"
        SELECT c.id AS console_run_id, c.change_request_id, c.command, left(c.output, 240) AS excerpt, rep.name AS repository
        FROM console_runs c
        JOIN change_requests cr ON cr.id = c.change_request_id
        JOIN repositories rep ON rep.id = cr.repository_id
        WHERE cr.repository_id IN ({...repository_ids})
          AND c.output ILIKE {needle}
        ORDER BY c.id DESC
        LIMIT 20
        "#,
    )
    .select_as::<ConsoleHit>()
    .await?;

    Ok(inertia::render(
        "Search",
        props! {
            q => query.q.clone(),
            session_hits,
            log_hits,
            console_hits,
        },
    ))
}
