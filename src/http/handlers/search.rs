use laravel::db::FromRow;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{Membership, Repository, User};
use crate::support::Redactor;

/// Chars of context kept on each side of the match in an excerpt.
const EXCERPT_SIDE: i32 = 80;

/// Hits per type per page.
const PER_PAGE: i64 = 20;

#[laravel::query]
pub struct SearchQuery {
    q: Option<String>,
    repository: Option<String>,
    r#type: Option<String>,
    page: Option<u64>,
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

/// One repository id row, for resolving the repository filter within the
/// readable set.
#[derive(FromRow)]
struct IdRow {
    id: u64,
}

/// One repository option for the filter dropdown.
#[derive(Clone, Serialize, FromRow)]
struct RepositoryOption {
    id: u64,
    name: String,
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

/// Percent-encodes a query value so any byte survives the URL unchanged.
fn url_encode(value: &str) -> String {
    let mut out = String::new();

    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }

    out
}

/// One URL for the search page with the given page and the current query and
/// filters, so next/prev links stay deep-linkable.
fn page_url(q: &str, repository: Option<&str>, r#type: &str, page: u64) -> String {
    let mut params = vec![format!("q={}", url_encode(q))];

    if let Some(name) = repository {
        params.push(format!("repository={}", url_encode(name)));
    }

    if r#type != "all" {
        params.push(format!("type={}", url_encode(r#type)));
    }

    if page > 1 {
        params.push(format!("page={page}"));
    }

    format!("/search?{}", params.join("&"))
}

/// The pagination block for one hit type: the current page, the per-type
/// total, and next/prev URLs that carry the query and filters.
fn pagination_block(q: &str, repository: Option<&str>, r#type: &str, page: u64, total: i64) -> serde_json::Value {
    let per_page = PER_PAGE as u64;
    let has_next = page.saturating_mul(per_page) < total as u64;
    let next = has_next.then(|| page_url(q, repository, r#type, page + 1));
    let prev = (page > 1).then(|| page_url(q, repository, r#type, page - 1));

    json!({
        "page": page,
        "per_page": per_page,
        "total": total,
        "prev": prev,
        "next": next,
    })
}

/// The log house's search: one box over agent transcripts, firing logs and
/// console output, reaching only the repositories the viewer can read. The
/// repository and type narrow the lists; every filter lives in the URL.
pub async fn show(user: Authenticated<User>, query: Query<SearchQuery>) -> laravel::Result<Page> {
    let q = query.q.clone().unwrap_or_default();

    // The trimmed query is the literal needle; the ILIKE pattern wraps it in
    // wildcards with every metacharacter escaped. The excerpt locates the
    // needle itself.
    let needle = q.trim().to_owned();
    let pattern = format!("%{}%", escape_like_literal(&needle));
    let side = EXCERPT_SIDE;
    let per_page = PER_PAGE;

    // The type filter is one of the declared values; anything else is refused
    // at this driving port, before any hit query runs.
    let r#type = match query.r#type.as_deref() {
        None | Some("all") => "all".to_owned(),
        Some(value @ ("sessions" | "logs" | "console")) => value.to_owned(),
        Some(other) => laravel::abort!(422, "unknown search type {other:?}"),
    };

    let repository_ids = readable_repositories(&user).await?;

    // The repository filter resolves only within the readable ids, so an
    // unreadable or unknown name yields zero hits and leaks no existence.
    let scope_ids: Vec<u64> = match &query.repository {
        None => repository_ids.clone(),
        // No readable repositories means no scope to resolve the name in;
        // skip the query so an empty IN list can never reach the database.
        Some(_) if repository_ids.is_empty() => Vec::new(),
        Some(name) => laravel::db::query!(
            r#"
            SELECT id FROM repositories
            WHERE name = {name} AND id IN ({...repository_ids})
            "#,
        )
        .select_as::<IdRow>()
        .await?
        .into_iter()
        .map(|row| row.id)
        .collect(),
    };

    // The repository options for the filter dropdown: the readable ones.
    let repositories: Vec<RepositoryOption> = if repository_ids.is_empty() {
        Vec::new()
    } else {
        laravel::db::query!(
            r#"
            SELECT id, name FROM repositories
            WHERE id IN ({...repository_ids})
            ORDER BY name ASC
            "#,
        )
        .select_as::<RepositoryOption>()
        .await?
    };

    let echo_q = if needle.is_empty() { None } else { Some(needle.clone()) };

    let repository_param = query.repository.clone();
    let filters = json!({ "repository": repository_param.clone(), "type": r#type });

    // The page param is 1-based and clamps to at least 1.
    let page = query.page.unwrap_or(1).max(1);
    let offset = page
        .saturating_sub(1)
        .saturating_mul(PER_PAGE as u64)
        .min(i64::MAX as u64) as i64;

    // An empty-after-trim query runs no hit queries at all.
    if needle.is_empty() || scope_ids.is_empty() {
        return Ok(inertia::render(
            "Search",
            props! {
                q => echo_q,
                filters => filters,
                counts => json!({ "sessions": 0, "logs": 0, "console": 0 }),
                pagination => json!({
                    "sessions": pagination_block(&needle, repository_param.as_deref(), &r#type, page, 0),
                    "logs": pagination_block(&needle, repository_param.as_deref(), &r#type, page, 0),
                    "console": pagination_block(&needle, repository_param.as_deref(), &r#type, page, 0),
                }),
                repositories => repositories,
                session_hits => Vec::<SessionHit>::new(),
                log_hits => Vec::<LogHit>::new(),
                console_hits => Vec::<ConsoleHit>::new(),
            },
        ));
    }

    // Per-type totals under the query and repository, so truncation is never
    // silent; the type filter narrows the lists, not the counts.
    let session_count: i64 = laravel::db::query!(
        r#"
        SELECT COUNT(*) FROM agent_session_lines l
        JOIN agent_runs r ON r.id = l.agent_run_id
        WHERE r.repository_id IN ({...scope_ids})
          AND l.content ILIKE {pattern}
        "#,
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let log_count: i64 = laravel::db::query!(
        r#"
        SELECT COUNT(*) FROM build_steps s
        JOIN builds b ON b.id = s.build_id
        WHERE b.repository_id IN ({...scope_ids})
          AND s.output ILIKE {pattern}
        "#,
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let console_count: i64 = laravel::db::query!(
        r#"
        SELECT COUNT(*) FROM console_runs c
        JOIN change_requests cr ON cr.id = c.change_request_id
        WHERE cr.repository_id IN ({...scope_ids})
          AND c.output ILIKE {pattern}
        "#,
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let counts = json!({
        "sessions": session_count,
        "logs": log_count,
        "console": console_count,
    });

    let want_sessions = r#type == "all" || r#type == "sessions";
    let want_logs = r#type == "all" || r#type == "logs";
    let want_console = r#type == "all" || r#type == "console";

    let session_hits: Vec<SessionHit> = if want_sessions {
        laravel::db::query!(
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
            WHERE r.repository_id IN ({...scope_ids})
              AND l.content ILIKE {pattern}
            ORDER BY l.agent_run_id DESC, l.sequence ASC
            LIMIT {per_page} OFFSET {offset}
            "#,
        )
        .select_as::<SessionHit>()
        .await?
    } else {
        Vec::new()
    };

    let log_hits: Vec<LogHit> = if want_logs {
        laravel::db::query!(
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
            WHERE b.repository_id IN ({...scope_ids})
              AND s.output ILIKE {pattern}
            ORDER BY s.build_id DESC, s.id ASC
            LIMIT {per_page} OFFSET {offset}
            "#,
        )
        .select_as::<LogHit>()
        .await?
    } else {
        Vec::new()
    };

    let console_hits: Vec<ConsoleHit> = if want_console {
        laravel::db::query!(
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
            WHERE cr.repository_id IN ({...scope_ids})
              AND c.output ILIKE {pattern}
            ORDER BY c.id DESC
            LIMIT {per_page} OFFSET {offset}
            "#,
        )
        .select_as::<ConsoleHit>()
        .await?
    } else {
        Vec::new()
    };

    let pagination = json!({
        "sessions": pagination_block(&needle, repository_param.as_deref(), &r#type, page, session_count),
        "logs": pagination_block(&needle, repository_param.as_deref(), &r#type, page, log_count),
        "console": pagination_block(&needle, repository_param.as_deref(), &r#type, page, console_count),
    });

    // Defense in depth on top of redact-before-persist: excerpts (and the
    // console command) are re-masked after the select, so even a row stored
    // before redaction existed never returns a raw secret.
    let repositories = Repository::query()
        .filter(Repository::id.is_in(repository_ids.clone()))
        .get()
        .await?;
    let redactor = Redactor::for_repositories(&repositories).await?;

    let session_hits = session_hits
        .into_iter()
        .map(|mut hit| {
            hit.excerpt_before = redactor.mask(&hit.excerpt_before);
            hit.excerpt_match = redactor.mask(&hit.excerpt_match);
            hit.excerpt_after = redactor.mask(&hit.excerpt_after);

            hit
        })
        .collect::<Vec<_>>();

    let log_hits = log_hits
        .into_iter()
        .map(|mut hit| {
            hit.excerpt_before = redactor.mask(&hit.excerpt_before);
            hit.excerpt_match = redactor.mask(&hit.excerpt_match);
            hit.excerpt_after = redactor.mask(&hit.excerpt_after);

            hit
        })
        .collect::<Vec<_>>();

    let console_hits = console_hits
        .into_iter()
        .map(|mut hit| {
            hit.command = redactor.mask(&hit.command);
            hit.excerpt_before = redactor.mask(&hit.excerpt_before);
            hit.excerpt_match = redactor.mask(&hit.excerpt_match);
            hit.excerpt_after = redactor.mask(&hit.excerpt_after);

            hit
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Search",
        props! {
            q => echo_q,
            filters => filters,
            counts => counts,
            pagination => pagination,
            repositories => repositories,
            session_hits,
            log_hits,
            console_hits,
        },
    ))
}
