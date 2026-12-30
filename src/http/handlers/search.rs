use laravel::db::FromRow;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Membership, Repository, User};

/// Chars of context kept on each side of the match in an excerpt.
const EXCERPT_SIDE: i32 = 80;

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
}

/// One hit in a session transcript: the session it belongs to and what it
/// said around the match. The excerpt is split around the first match so the
/// page can highlight the match itself as plain text.
#[derive(Clone, Serialize, FromRow)]
pub struct SessionHit {
    pub agent_run_id: u64,
    pub prompt: String,
    pub excerpt_before: String,
    pub excerpt_match: String,
    pub excerpt_after: String,
    pub repository: String,
}

/// One hit in a firing's logs: the firing it belongs to and the output around
/// the match, split like every hit's excerpt.
#[derive(Clone, Serialize, FromRow)]
pub struct LogHit {
    pub build_id: u64,
    pub name: String,
    pub excerpt_before: String,
    pub excerpt_match: String,
    pub excerpt_after: String,
    pub repository: String,
}

/// One hit in the console: the command and its output, attached to the
/// change request it ran in. The excerpt is split around the first match so
/// the page can highlight the match itself as plain text.
#[derive(Clone, Serialize, FromRow)]
pub struct ConsoleHit {
    pub console_run_id: u64,
    pub change_request_id: u64,
    pub command: String,
    pub excerpt_before: String,
    pub excerpt_match: String,
    pub excerpt_after: String,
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

/// Escapes the LIKE metacharacters in a literal so the query matches
/// literally: the escape character itself, then `%` and `_`. ILIKE's default
/// escape character is the backslash, so the bound pattern honors these.
fn escape_like_literal(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for c in value.chars() {
        if c == '\\' || c == '%' || c == '_' {
            out.push('\\');
        }

        out.push(c);
    }

    out
}

/// The log house's search: one box over agent transcripts and firing logs,
/// reaching only the repositories the viewer can read.
pub async fn show(user: Authenticated<User>, query: Query<SearchQuery>) -> laravel::Result<Page> {
    let q = query.q.clone().unwrap_or_default();

    let repository_ids = readable_repositories(&user).await?;

    // The trimmed query is the literal needle; the ILIKE pattern wraps it in
    // wildcards (ILIKE's default escape character is the backslash, so the
    // pattern's escapes are honored). The excerpt locates the needle itself.
    let needle = q.trim().to_owned();
    let pattern = format!("%{}%", escape_like_literal(&needle));
    let side = EXCERPT_SIDE;

    if needle.is_empty() || repository_ids.is_empty() {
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
        SELECT l.agent_run_id, r.prompt, rep.name AS repository,
               CASE WHEN p.pos - 1 > {side}
                    THEN '…' || substring(l.content from p.pos - {side} for {side})
                    ELSE substring(l.content from 1 for p.pos - 1) END AS excerpt_before,
               substring(l.content from p.pos for length({needle})) AS excerpt_match,
               CASE WHEN length(l.content) - p.pos + 1 - length({needle}) > {side}
                    THEN substring(l.content from p.pos + length({needle}) for {side}) || '…'
                    ELSE substring(l.content from p.pos + length({needle})) END AS excerpt_after
        FROM agent_session_lines l
        JOIN agent_runs r ON r.id = l.agent_run_id
        JOIN repositories rep ON rep.id = r.repository_id
        CROSS JOIN LATERAL (SELECT strpos(lower(l.content), lower({needle})) AS pos) p
        WHERE r.repository_id IN ({...repository_ids})
          AND l.content ILIKE {pattern}
        ORDER BY l.agent_run_id DESC, l.sequence ASC
        LIMIT 20
        "#,
    )
    .select_as::<SessionHit>()
    .await?;

    let log_hits: Vec<LogHit> = laravel::db::query!(
        r#"
        SELECT s.build_id, s.name, rep.name AS repository,
               CASE WHEN p.pos - 1 > {side}
                    THEN '…' || substring(s.output from p.pos - {side} for {side})
                    ELSE substring(s.output from 1 for p.pos - 1) END AS excerpt_before,
               substring(s.output from p.pos for length({needle})) AS excerpt_match,
               CASE WHEN length(s.output) - p.pos + 1 - length({needle}) > {side}
                    THEN substring(s.output from p.pos + length({needle}) for {side}) || '…'
                    ELSE substring(s.output from p.pos + length({needle})) END AS excerpt_after
        FROM build_steps s
        JOIN builds b ON b.id = s.build_id
        JOIN repositories rep ON rep.id = b.repository_id
        CROSS JOIN LATERAL (SELECT strpos(lower(s.output), lower({needle})) AS pos) p
        WHERE b.repository_id IN ({...repository_ids})
          AND s.output ILIKE {pattern}
        ORDER BY s.build_id DESC, s.id ASC
        LIMIT 20
        "#,
    )
    .select_as::<LogHit>()
    .await?;

    let console_hits: Vec<ConsoleHit> = laravel::db::query!(
        r#"
        SELECT c.id AS console_run_id, c.change_request_id, c.command, rep.name AS repository,
               CASE WHEN p.pos - 1 > {side}
                    THEN '…' || substring(c.output from p.pos - {side} for {side})
                    ELSE substring(c.output from 1 for p.pos - 1) END AS excerpt_before,
               substring(c.output from p.pos for length({needle})) AS excerpt_match,
               CASE WHEN length(c.output) - p.pos + 1 - length({needle}) > {side}
                    THEN substring(c.output from p.pos + length({needle}) for {side}) || '…'
                    ELSE substring(c.output from p.pos + length({needle})) END AS excerpt_after
        FROM console_runs c
        JOIN change_requests cr ON cr.id = c.change_request_id
        JOIN repositories rep ON rep.id = cr.repository_id
        CROSS JOIN LATERAL (SELECT strpos(lower(c.output), lower({needle})) AS pos) p
        WHERE cr.repository_id IN ({...repository_ids})
          AND c.output ILIKE {pattern}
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
