use laravel::axum::body::Body;
use laravel::config::config;
use laravel::http::Response;
use laravel::prelude::*;
use laravel::process::Process;

use crate::jobs::AfterPush;
use crate::models::{Repository, RepositoryPolicy};
use crate::support;

/// Answers git's smart HTTP protocol by running `git http-backend` as a CGI
/// process and translating its output into an HTTP response.
///
/// Every exchange authenticates: the git access token the Settings page
/// minted, sent as HTTP basic by git clients. Fetching needs a token held
/// by someone with access to the repository; pushing needs write access.
pub async fn info_refs(
    repository: Repository,
    Params((_, path)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    // The advertisement for receive-pack opens a push, so it demands the
    // same access the push itself will.
    let push = path.ends_with("git-receive-pack")
        || request
            .uri()
            .query()
            .is_some_and(|query| query.contains("service=git-receive-pack"));

    if push && repository.archived {
        return Ok(archived_refusal());
    }

    let user = match authorize(&repository, &request, push).await? {
        Some(user) => user,
        None => return Ok(challenge()),
    };

    bridge(repository, path, request, Some(user), Vec::new()).await
}

pub async fn service(
    repository: Repository,
    Params((_, path)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let push = path.ends_with("git-receive-pack");

    // An archived repository is read-only: receive-pack is refused with
    // the reason, before any credentials are checked.
    if push && repository.archived {
        return Ok(archived_refusal());
    }

    // A push changes the repository's history, so it needs a token held by
    // a user with write access.
    let user = match authorize(&repository, &request, push).await? {
        Some(user) => user,
        None => return Ok(challenge()),
    };

    let repository_id = repository.id;

    // The browser's landing updates the default branch ref directly; a git
    // client may not push it. This is defense in depth beside the pre-receive
    // hook. Other branches accept direct pushes from write members. The
    // pushed refs are threaded into AfterPush so runs fire for exactly the
    // pushed branches.
    let mut pushed_branches = Vec::new();

    if push && let Some(body) = request.content() {
        let default_branch = support::default_branch(repository_id).await?;

        if updates_ref(body, &format!("refs/heads/{default_branch}")) {
            return Ok(laravel::http::Response::new(format!(
                "kiln: direct pushes to {default_branch} (the default branch) are disabled — open a change request and land it with evidence.\n"
            ))
            .with_status(403));
        }

        pushed_branches = updated_branches(body);
    }

    bridge(repository, path, request, Some(user), pushed_branches).await
}

/// Whether a git receive-pack request updates the named ref. Smart HTTP
/// sends pkt-line command records before the pack; we only need the ref name.
fn updates_ref(body: &[u8], refname: &str) -> bool {
    let needle = refname.as_bytes();

    for payload in pkt_line_payloads(body) {
        if payload.windows(needle.len()).any(|window| window == needle) {
            return true;
        }
    }

    false
}

/// The branch names (`refs/heads/...`) a receive-pack request updates, minus
/// deletions (a zero new sha). Threaded into `AfterPush` so a push fires
/// runs for exactly these branches.
fn updated_branches(body: &[u8]) -> Vec<String> {
    let mut branches = Vec::new();

    for payload in pkt_line_payloads(body) {
        // A command record is `<old> <new> <refname>` with optional
        // capabilities after a NUL on the first record.
        let line = payload.split(|byte| *byte == 0).next().unwrap_or(payload);
        let Ok(line) = std::str::from_utf8(line) else { continue };

        let mut fields = line.split_whitespace();

        let (Some(_old), Some(new), Some(refname)) = (fields.next(), fields.next(), fields.next()) else {
            continue;
        };

        if new.chars().all(|digit| digit == '0') {
            continue;
        }

        if let Some(branch) = refname.strip_prefix("refs/heads/") {
            branches.push(branch.to_owned());
        }
    }

    branches
}

/// The pkt-line payloads of a smart-HTTP request body, in order.
fn pkt_line_payloads(body: &[u8]) -> Vec<&[u8]> {
    let mut payloads = Vec::new();
    let mut offset = 0;

    while offset + 4 <= body.len() {
        let Some(length) = std::str::from_utf8(&body[offset..offset + 4])
            .ok()
            .and_then(|text| usize::from_str_radix(text, 16).ok())
        else {
            break;
        };

        if length == 0 || length < 4 || offset + length > body.len() {
            break;
        }

        payloads.push(&body[offset + 4..offset + length]);

        offset += length;
    }

    payloads
}

/// Authenticates the request's git access token and checks it against the
/// repository. A push needs `write`, anything else `view`. `None` means no
/// token arrived or the token belongs to no one; the caller answers with
/// git's basic-auth challenge.
async fn authorize(
    repository: &Repository,
    request: &Request,
    push: bool,
) -> laravel::Result<Option<crate::models::User>> {
    let Some(header) = request.header("authorization") else {
        return Ok(None);
    };

    let Some(user) = support::authenticate_git_token(header).await? else {
        return Ok(None);
    };

    if push {
        user.authorize(RepositoryPolicy::write, repository).await?;
    } else {
        user.authorize(RepositoryPolicy::view, repository).await?;
    }

    Ok(Some(user))
}

async fn bridge(
    repository: Repository,
    path: String,
    request: Request,
    user: Option<crate::models::User>,
    pushed_branches: Vec<String>,
) -> laravel::Result<Response> {
    let method = request.method().as_str().to_owned();

    let query = request.uri().query().unwrap_or_default().to_owned();

    let mut cgi = Process::new(["git", "http-backend"])
        .timeout(30.minutes())
        .env(
            "GIT_PROJECT_ROOT",
            config().app.storage_path("repos").display().to_string(),
        )
        .env("GIT_HTTP_EXPORT_ALL", "1")
        .env("PATH_INFO", format!("/{}.git/{path}", repository.id))
        .env("REQUEST_METHOD", &method)
        .env("QUERY_STRING", &query)
        .env("GIT_PROTOCOL", request.header("git-protocol").unwrap_or_default())
        .remove_env("GIT_DIR");

    if let Some(user) = &user {
        cgi = cgi.env("REMOTE_USER", user.email.as_str());
    }

    if let Some(content_type) = request.header("content-type") {
        cgi = cgi.env("CONTENT_TYPE", content_type);
    }

    if method == "POST" {
        let body = request.content().or_abort(400)?.clone();

        cgi = cgi.env("CONTENT_LENGTH", body.len().to_string()).input(&body[..]);
    }

    let result = cgi.run().await?.ensure_successful()?;

    let output = result.output_bytes();

    if method == "POST" && path.ends_with("git-receive-pack") {
        AfterPush {
            repository_id: repository.id,
            branches: pushed_branches,
        }
        .dispatch()
        .await?;
    }

    let (headers, body) = split_cgi_output(output);

    // Skip any blank lines between the CGI header block and the body.
    let body = &body[body
        .iter()
        .take_while(|byte| **byte == b'\r' || **byte == b'\n')
        .count()..];

    let mut builder = laravel::axum::http::Response::builder().status(status_from(&headers));

    for (name, value) in &headers {
        if !name.eq_ignore_ascii_case("status") {
            builder = builder.header(name.as_str(), value.as_str());
        }
    }

    let response = builder
        .body(Body::from(body.to_vec()))
        .map_err(|error| laravel::Error::msg(error.to_string()))?;

    Ok(laravel::http::Response::from_http(response))
}

fn split_cgi_output(output: &[u8]) -> (Vec<(String, String)>, &[u8]) {
    let Some(split) = find(output, b"\r\n\r\n").or_else(|| find(output, b"\n\n")) else {
        return (Vec::new(), output);
    };

    let header_length = if output[split + 1] == b'\r' { 4 } else { 2 };

    let header_block = String::from_utf8_lossy(&output[..split]).to_string();

    let headers = header_block
        .lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect();

    (headers, &output[split + header_length..])
}

fn status_from(headers: &[(String, String)]) -> u16 {
    headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("status"))
        .and_then(|(_, value)| value.split(' ').next())
        .and_then(|code| code.parse().ok())
        .unwrap_or(200)
}

/// Asks the git client for credentials with HTTP basic authentication.
fn challenge() -> laravel::http::Response {
    laravel::http::Response::new("")
        .with_status(401)
        .with_header("WWW-Authenticate", r#"Basic realm="kiln", charset="UTF-8""#)
}

/// An archived repository refuses pushes with the reason, the same way the
/// trunk refusal reads.
fn archived_refusal() -> laravel::http::Response {
    laravel::http::Response::new("kiln: this repository is archived and read-only — unarchive it to push again.\n")
        .with_status(403)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::{updated_branches, updates_ref};

    #[test]
    fn finds_a_default_branch_update_in_a_pkt_line() {
        let line = format!(
            "{} {} refs/heads/main\0 report-status\n",
            "a".repeat(40),
            "b".repeat(40)
        );
        let body = format!("{:04x}{line}0000", line.len() + 4);

        assert!(updates_ref(body.as_bytes(), "refs/heads/main"));
        assert!(!updates_ref(body.as_bytes(), "refs/heads/change/1"));
    }

    #[test]
    fn updated_branches_names_pushed_heads_and_skips_deletions() {
        let push = format!(
            "{} {} refs/heads/feature/x\0 report-status\n",
            "a".repeat(40),
            "b".repeat(40)
        );
        let delete = format!("{} {} refs/heads/old\n", "c".repeat(40), "0".repeat(40));
        let body = format!("{:04x}{push}{:04x}{delete}0000", push.len() + 4, delete.len() + 4);

        assert_eq!(updated_branches(body.as_bytes()), vec!["feature/x".to_owned()]);
    }
}
