use laravel::model::update;

use crate::models::{GitSourceCredential, User};
use crate::support::{self, AgentConfig, AgentSkill};

/// Installs an agent skill for a user: a git URL is cloned, a local path is
/// copied, into `storage/app/agent-skills/{user}/{name}`. The skill must
/// contain a `SKILL.md`.
///
/// The clone or copy lands in a staging directory first; only a package that
/// passes the install-dir containment check (K6) moves into place, so a
/// failed install leaves no directory and no agent_config entry (K7). A
/// stored host credential reaches the git child only on an exact https host
/// match, via the per-invocation helper on argv and the env-only token
/// pair (K1, K3, K11), and clone failures are sanitized before they reach a
/// person (K8).
pub async fn install_agent_skill(user: &User, name: &str, source: &str) -> laravel::Result<AgentSkill> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        laravel::abort!(422, "the skill name may only contain letters, digits, `-` and `_`");
    }

    // K6: a dotdot segment can never name an install dir (the charset rule
    // already excludes `/` and `.`; this names the invariant explicitly).
    if name.split(['/', '\\']).any(|segment| segment == "..") {
        laravel::abort!(422, "the skill name must not contain a `..` segment");
    }

    let skill = AgentSkill {
        name: name.to_owned(),
        source: source.to_owned(),
        enabled: true,
    };

    let dir = skill.dir(user.id);
    let user_base = std::path::Path::new(&dir)
        .parent()
        .expect("the skill dir has a parent")
        .to_path_buf();

    // K2: scheme sources are validated before any clone; a URL with embedded
    // user:pass@ is refused here, before any git process runs.
    let parsed = support::git_source::parse_install_source(source)?;

    // L1/K3/K11: a stored credential attaches only on an exact https host
    // match; every other source clones with no credential env at all.
    let credential = match &parsed {
        Some(url) if url.scheme == "https" => GitSourceCredential::query()
            .filter(GitSourceCredential::user_id.eq(user.id) & GitSourceCredential::host.eq(&url.host))
            .first()
            .await?
            .map(|credential| (credential.host.clone(), (*credential.token).clone())),
        _ => None,
    };

    let is_git_url = parsed.is_some() || source.starts_with("git@") || source.ends_with(".git");
    let scheme_url = parsed.is_some();

    // K8: every token the user holds is a sanitization secret, so git output
    // can never carry any of them — raw or percent-encoded — into a response
    // or a log, on whichever failure path runs.
    let secret_tokens = support::git_source::user_secret_tokens(user.id).await?;

    // K6: the install dir must stay under the configured base with no
    // symlink component — checked before anything is written and again
    // before the move.
    tokio::fs::create_dir_all(&user_base).await?;
    support::git_source::ensure_install_dir_within_base(std::path::Path::new(&dir), &user_base)?;

    let staging = support::git_source::install_staging_dir(&dir);
    tokio::fs::remove_dir_all(&staging).await.ok();

    let installed: laravel::Result<AgentSkill> = async {
        if is_git_url {
            support::git_source::clone_install(
                source,
                &staging,
                credential.as_ref().map(|(host, token)| (host.as_str(), token.as_str())),
            )
            .await
            .map_err(|error| {
                // K8/L2 on every failure path, not only scheme URLs: the
                // message is sanitized before it becomes an error at all, so
                // no token (raw or percent-encoded), userinfo or private IP
                // survives into a response or a log.
                let message = format!("couldn't clone the skill from {source}: {error}");
                let secrets: Vec<&str> = secret_tokens.iter().map(String::as_str).collect();
                let message = support::git_source::sanitize_error(&message, &secrets);

                if scheme_url {
                    // The refusal names the credential-free source (409).
                    laravel::Error::from(support::refused(message))
                } else {
                    // A bare path/.git source keeps the plain 500, whose
                    // message the error page hides; it is sanitized too.
                    laravel::Error::msg(message)
                }
            })?;
        } else {
            let source_dir = std::path::Path::new(source);

            if !source_dir.is_dir() {
                laravel::abort!(422, "{source} is neither a git URL nor a local directory");
            }

            support::git_source::copy_dir_without_symlinks(source_dir, std::path::Path::new(&staging))?;
        }

        if !tokio::fs::metadata(format!("{staging}/SKILL.md")).await.is_ok() {
            laravel::abort!(422, "the skill at {source} has no SKILL.md");
        }

        // K6: containment on the staged package and on the final dir before
        // the move; a symlinked install dir is refused here.
        support::git_source::ensure_install_dir_within_base(std::path::Path::new(&staging), &user_base)?;
        support::git_source::ensure_install_dir_within_base(std::path::Path::new(&dir), &user_base)?;

        tokio::fs::remove_dir_all(&dir).await.ok();
        tokio::fs::rename(&staging, &dir).await?;

        support::git_source::ensure_install_dir_within_base(std::path::Path::new(&dir), &user_base)?;

        let mut user = user.clone();

        let mut config = AgentConfig::for_user(user.agent_config.as_ref());

        config.skills.retain(|skill| skill.name != name);
        config.skills.push(skill.clone());

        update!(user {
            agent_config: Some(laravel::db::Json(config)),
        })
        .await?;

        Ok(skill)
    }
    .await;

    if let Err(error) = installed {
        // K7: a failed install leaves no staging directory behind.
        tokio::fs::remove_dir_all(&staging).await.ok();

        return Err(error);
    }

    installed
}

/// Removes an installed skill and its files.
pub async fn uninstall_agent_skill(user: &User, name: &str) -> laravel::Result<()> {
    let mut user = user.clone();

    let mut config = AgentConfig::for_user(user.agent_config.as_ref());

    let Some(skill) = config.skills.iter().find(|skill| skill.name == name).cloned() else {
        laravel::abort!(404, "no skill named {name} is installed");
    };

    config.skills.retain(|skill| skill.name != name);

    update!(user {
        agent_config: Some(laravel::db::Json(config)),
    })
    .await?;

    tokio::fs::remove_dir_all(skill.dir(user.id)).await.ok();

    Ok(())
}
