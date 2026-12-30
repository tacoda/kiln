//! The shared credential channel for git source URLs (feature
//! git-source-credentials): an import or install URL is parsed once, a
//! stored per-user host credential attaches to the git child only on an
//! exact https host match, and the token rides the child's environment —
//! never its argv (K1). Failures are sanitized before they reach a person
//! (K8), and clones land in a staging directory first, then move into
//! place, so a failed clone leaves nothing behind (K7).

use laravel::config;
use laravel::process::Process;
use laravel::time::ToSpan;

use crate::models::GitSourceCredential;
use crate::support;

/// The environment variable carrying the token to the git child.
pub const TOKEN_ENV: &str = "KILN_GIT_SOURCE_TOKEN";
/// The environment variable carrying the username the helper answers with.
pub const USER_ENV: &str = "KILN_GIT_SOURCE_USER";
/// The environment variable carrying the host the helper answers for, so a
/// redirect to another host receives no credential (the stdin host gate).
pub const HOST_ENV: &str = "KILN_GIT_SOURCE_HOST";

/// Normalizes a host for matching (K3, L4): trimmed, lowercased, with one
/// trailing dot removed. A port stays part of the key. Idempotent.
pub fn normalize_host(host: &str) -> String {
    let host = host.trim().to_lowercase();

    host.strip_suffix('.').unwrap_or(&host).to_owned()
}

/// One parsed import/install URL: its scheme and its normalized host. URLs
/// with embedded user:pass@ credentials never parse (K2) — they are refused
/// at validation before this ever runs, and again here before any network
/// call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportUrl {
    pub scheme: String,
    /// The normalized authority (host with optional port); empty for a
    /// `file://` URL with an empty authority.
    pub host: String,
}

/// Parses an import URL into its scheme and normalized host, refusing
/// anything that is not an http(s)/file URL or that carries userinfo.
pub fn parse_import_url(url: &str) -> laravel::Result<ImportUrl> {
    let refuse =
        || support::refused("the import URL must be an http(s) or file:// URL without embedded user:pass@ credentials");

    let Some((scheme, rest)) = url.split_once("://") else {
        return Err(refuse().into());
    };

    let scheme = scheme.to_ascii_lowercase();

    if !matches!(scheme.as_str(), "http" | "https" | "file") {
        return Err(refuse().into());
    }

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];

    if authority.contains('@') {
        return Err(refuse().into());
    }

    Ok(ImportUrl {
        scheme,
        host: normalize_host(authority),
    })
}

/// The environment pair that carries a stored credential to the git child:
/// the host the helper may answer for, the username, and the token itself —
/// all env-only, so `ps` and argv never show the secret (K1).
pub fn credential_env(host: &str, token: &str) -> Vec<(String, String)> {
    vec![
        (HOST_ENV.to_owned(), host.to_owned()),
        (USER_ENV.to_owned(), "kiln".to_owned()),
        (TOKEN_ENV.to_owned(), token.to_owned()),
    ]
}

/// The per-invocation credential-helper arguments (same pattern as the mirror
/// sync): the empty helper first clears any helper the machine's git config
/// would fall back to, then a helper that answers only when git's stdin asks
/// for exactly the stored host — a redirect to another host gets nothing.
/// The command line carries the helper script and variable names only, never
/// the token.
pub fn credential_helper_args() -> Vec<String> {
    vec![
        "-c".to_owned(),
        "credential.helper=".to_owned(),
        "-c".to_owned(),
        // Deliberately quote-free so the rendered argv keeps the host gate contiguous (no secret material on the line).
        "credential.helper=!f() { if grep -Fqx host=$KILN_GIT_SOURCE_HOST; then echo username=$KILN_GIT_SOURCE_USER; echo password=$KILN_GIT_SOURCE_TOKEN; fi; }; f"
            .to_owned(),
    ]
}

/// Whether a source string is scp-style SSH syntax (`[user@]host:path`):
/// git itself treats a colon before the first slash as scp-like, so the kiln
/// refuses that shape outright — SSH sources are out of scope (issue #18)
/// and must never reach a clone or receive a stored credential (K2).
pub fn is_scp_style(source: &str) -> bool {
    if source.contains("://") {
        return false;
    }

    source.split('/').next().unwrap_or(source).contains(':')
}

/// Parses an install source (K2): a bare local path returns `None`; an
/// scp-style/SSH source (`git@host:path`) is refused with 422 here, before
/// any git process runs; a scheme URL must be http(s) or file:// without
/// embedded user:pass@ — anything else is refused with 422 as well.
pub fn parse_install_source(source: &str) -> laravel::Result<Option<ImportUrl>> {
    if !source.contains("://") {
        if is_scp_style(source) {
            laravel::abort!(
                422,
                "scp-style/SSH git sources (git@host:path) are not supported — use an https:// URL without embedded credentials"
            );
        }

        return Ok(None);
    }

    match parse_import_url(source) {
        Ok(parsed) => Ok(Some(parsed)),
        Err(_) => laravel::abort!(
            422,
            "the source URL must be an http(s) or file:// URL without embedded user:pass@ credentials"
        ),
    }
}

/// Every token a user has stored, decrypted, for the sanitizer (K8): a failure
/// message is scrubbed of every token the user holds, not only the one the
/// attempted clone carried — git output can quote any of them.
pub async fn user_secret_tokens(user_id: u64) -> laravel::Result<Vec<String>> {
    Ok(GitSourceCredential::query()
        .filter(GitSourceCredential::user_id.eq(user_id))
        .get()
        .await?
        .into_iter()
        .map(|credential| (*credential.token).clone())
        .collect())
}

/// The install staging directory a skill/plugin clone or copy lands in before
/// it passes the containment check and moves to its final install directory.
pub fn install_staging_dir(dir: &str) -> String {
    format!("{dir}.staging")
}

/// Clones `url` (shallow) into the install staging directory. When
/// `credential` is `Some((host, token))` the clone's argv carries the
/// per-invocation host-gated credential helper and its env carries the
/// token pair; otherwise argv is the plain `git clone --depth 1 <url>
/// <staging>` and no credential env is attached (K1, K11).
pub async fn clone_install(url: &str, staging: &str, credential: Option<(&str, &str)>) -> laravel::Result<()> {
    let mut argv: Vec<String> = vec!["git".to_owned()];

    if credential.is_some() {
        argv.extend(credential_helper_args());
    }

    argv.extend([
        "clone".to_owned(),
        "--depth".to_owned(),
        "1".to_owned(),
        url.to_owned(),
        staging.to_owned(),
    ]);

    let mut command = Process::new(argv).timeout(10.minutes());

    if let Some((host, token)) = credential {
        for (key, value) in credential_env(host, token) {
            command = command.env(key, value);
        }
    }

    command.run().await?.ensure_successful().map_err(laravel::Error::from)?;

    Ok(())
}

/// K6/L5: an install dir must stay under `base`, lexically and on the real
/// filesystem — after canonicalizing, the dir is under the canonical base,
/// and no component between them is a symlink. Dotdot segments are
/// normalized lexically before the prefix check, so a name that would
/// escape refuses instead of silently pointing elsewhere. Refused with 422.
pub fn ensure_install_dir_within_base(dir: &std::path::Path, base: &std::path::Path) -> laravel::Result<()> {
    std::fs::create_dir_all(base)?;
    let base = std::fs::canonicalize(base)
        .map_err(|error| laravel::Error::msg(format!("the install base {}: {error}", base.display())))?;

    // Absolutize against the canonical working directory, then normalize
    // lexically so `..` segments cannot hide an escape.
    let cwd = std::fs::canonicalize(std::env::current_dir()?)?;
    let absolute = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        cwd.join(dir)
    };

    let mut normalized = std::path::PathBuf::new();

    for component in absolute.components() {
        match component {
            std::path::Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            std::path::Component::RootDir => normalized.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::Normal(segment) => normalized.push(segment),
        }
    }

    if !normalized.starts_with(&base) {
        laravel::abort!(422, "the install directory must stay under {}", base.display());
    }

    // No component between the base and the dir may be a symlink.
    let Ok(relative) = normalized.strip_prefix(&base) else {
        laravel::abort!(422, "the install directory must stay under {}", base.display());
    };

    let mut component_path = base.clone();

    for component in relative.components() {
        component_path.push(component);

        if let Ok(metadata) = std::fs::symlink_metadata(&component_path)
            && metadata.file_type().is_symlink()
        {
            laravel::abort!(
                422,
                "the install path {} goes through a symlink",
                component_path.display()
            );
        }
    }

    // If the dir already exists, its canonical path must also stay under the
    // base (a symlinked dir canonicalizes to its target).
    if let Ok(canonical) = std::fs::canonicalize(&normalized)
        && !canonical.starts_with(&base)
    {
        laravel::abort!(422, "the install directory must stay under {}", base.display());
    }

    Ok(())
}

/// Copies a local source directory into an install staging dir, refusing any
/// symlink (K6/L5): a symlinked entry could point outside the source and
/// copy content from outside the install base. Refused with 422; the caller
/// removes the partial staging dir.
pub fn copy_dir_without_symlinks(from: &std::path::Path, to: &std::path::Path) -> laravel::Result<()> {
    if let Ok(metadata) = std::fs::symlink_metadata(from)
        && metadata.file_type().is_symlink()
    {
        laravel::abort!(
            422,
            "the source {} is a symlink; install from a real directory",
            from.display()
        );
    }

    std::fs::create_dir_all(to)?;

    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let to_path = to.join(entry.file_name());

        if file_type.is_symlink() {
            laravel::abort!(
                422,
                "the source contains a symlink ({}); symlinks are not installed",
                entry.path().display()
            );
        } else if file_type.is_dir() {
            copy_dir_without_symlinks(&entry.path(), &to_path)?;
        } else {
            std::fs::copy(entry.path(), to_path)?;
        }
    }

    Ok(())
}

/// The import staging directory a clone lands in before it moves to its
/// final repository directory.
pub fn import_staging_dir(repository_id: u64) -> String {
    config()
        .app
        .storage_path(format!("imports/{repository_id}.tmp"))
        .display()
        .to_string()
}

/// Clones `url` bare into the repository's staging directory, then moves it
/// to the repository directory (temp-then-move, K7). When `credential` is
/// `Some((host, token))` the clone's argv carries the per-invocation helper
/// and its env carries the token pair; otherwise argv is the plain
/// `git clone --bare <url> <dir>` and no credential env is attached (K11).
/// On any failure the staging directory is removed again.
pub async fn clone_bare(url: &str, repository_id: u64, credential: Option<(&str, &str)>) -> laravel::Result<()> {
    let staging = import_staging_dir(repository_id);
    let destination = support::repository_dir(repository_id);

    tokio::fs::remove_dir_all(&staging).await.ok();
    tokio::fs::remove_dir_all(&destination).await.ok();

    for parent in [
        std::path::Path::new(&staging).parent(),
        std::path::Path::new(&destination).parent(),
    ]
    .into_iter()
    .flatten()
    {
        tokio::fs::create_dir_all(parent).await?;
    }

    // The staging directory exists before the clone: git accepts an empty
    // target, and the move below always has something to rename.
    tokio::fs::create_dir_all(&staging).await?;

    let mut argv: Vec<String> = vec!["git".to_owned()];

    if credential.is_some() {
        argv.extend(credential_helper_args());
    }

    argv.extend(["clone".to_owned(), "--bare".to_owned(), url.to_owned(), staging.clone()]);

    let mut command = Process::new(argv).timeout(10.minutes());

    if let Some((host, token)) = credential {
        for (key, value) in credential_env(host, token) {
            command = command.env(key, value);
        }
    }

    let cloned = async {
        command.run().await?.ensure_successful().map_err(laravel::Error::from)?;

        tokio::fs::rename(&staging, &destination).await?;

        Ok::<(), laravel::Error>(())
    }
    .await;

    if cloned.is_err() {
        tokio::fs::remove_dir_all(&staging).await.ok();
    }

    cloned
}

/// Sanitizes a failure message before it reaches a person (K8, L2): every
/// secret is removed raw and in any percent-encoded form, userinfo in URLs
/// is stripped, and private/link-local IP literals are redacted.
pub fn sanitize_error(message: &str, secrets: &[&str]) -> String {
    let mut text: Vec<char> = message.chars().collect();

    for secret in secrets {
        let secret: Vec<char> = secret.chars().collect();

        if !secret.is_empty() {
            text = redact_encoded_matches(&text, &secret);
        }
    }

    let text = redact_userinfo(&text);

    redact_private_addresses(&text).into_iter().collect()
}

/// Replaces every occurrence of `secret` — each character either literally or
/// as a `%XX` percent-encoding — with `[redacted]`.
fn redact_encoded_matches(text: &[char], secret: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;

    while i < text.len() {
        match encoded_match_len(text, i, secret) {
            Some(len) => {
                out.extend("[redacted]".chars());
                i += len;
            }
            None => {
                out.push(text[i]);
                i += 1;
            }
        }
    }

    out
}

/// The length of the match of `secret` starting at `start`, where each secret
/// character matches itself or its `%XX` form (hex digits case-insensitive).
fn encoded_match_len(text: &[char], start: usize, secret: &[char]) -> Option<usize> {
    let mut i = start;

    for &expected in secret {
        if i >= text.len() {
            return None;
        }

        if text[i] == expected {
            i += 1;
            continue;
        }

        if text[i] == '%'
            && i + 2 < text.len()
            && let (Some(hi), Some(lo)) = (text[i + 1].to_digit(16), text[i + 2].to_digit(16))
            && ((hi << 4) | lo) == expected as u32
        {
            i += 3;
            continue;
        }

        return None;
    }

    Some(i - start)
}

/// Strips `user:pass@` from URLs in the text, keeping the host visible.
fn redact_userinfo(text: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;

    while i < text.len() {
        if text[i] == ':' && i + 2 < text.len() && text[i + 1] == '/' && text[i + 2] == '/' {
            out.extend([':', '/', '/']);
            i += 3;

            let start = i;

            while i < text.len()
                && !matches!(
                    text[i],
                    '/' | '?' | '#' | '"' | '\'' | '<' | '>' | ' ' | '\t' | '\n' | '\r'
                )
            {
                i += 1;
            }

            let authority = &text[start..i];

            if let Some(at) = authority.iter().rposition(|&c| c == '@') {
                out.extend("[redacted]@".chars());
                out.extend(authority[at + 1..].iter());
            } else {
                out.extend(authority.iter());
            }
        } else {
            out.push(text[i]);
            i += 1;
        }
    }

    out
}

/// Redacts private, loopback, link-local and CGNAT IPv4 literals and the
/// IPv6 equivalents (`::1`, `fe80::/10`, `fc00::/7`) from the text.
fn redact_private_addresses(text: &[char]) -> Vec<char> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;

    while i < text.len() {
        let c = text[i];
        let in_run = c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '%');

        if !in_run {
            out.push(c);
            i += 1;
            continue;
        }

        let start = i;

        while i < text.len() && (text[i].is_ascii_alphanumeric() || matches!(text[i], '.' | ':' | '%')) {
            i += 1;
        }

        let run = &text[start..i];

        if is_private_address(run) {
            out.extend("[redacted]".chars());
        } else {
            out.extend(run.iter());
        }
    }

    out
}

/// Whether one whitespace-free run is a private/reserved IP literal.
fn is_private_address(run: &[char]) -> bool {
    let text: String = run.iter().collect();
    let lower = text.to_lowercase();

    if lower.contains(':') {
        // IPv6: loopback, link-local fe80::/10, or unique-local fc00::/7.
        let first = lower.split(':').next().unwrap_or("");

        return lower == "::1"
            || lower.starts_with("::1/")
            || (first.starts_with("fe8")
                || first.starts_with("fe9")
                || first.starts_with("fea")
                || first.starts_with("feb"))
            || first.starts_with("fc")
            || first.starts_with("fd");
    }

    let parts: Vec<&str> = lower.split('.').collect();

    if parts.len() != 4 {
        return false;
    }

    let Ok(octets): Result<Vec<u8>, _> = parts.iter().map(|part| part.parse::<u8>()).collect() else {
        return false;
    };

    let [a, b, _c, _d] = [octets[0], octets[1], octets[2], octets[3]];

    a == 0
        || a == 10
        || a == 127
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
}
