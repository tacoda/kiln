use laravel::model::update;

use crate::models::{GitSourceCredential, User};
use crate::support::{self, AgentConfig, AgentPlugin};

/// Installs an agent plugin for a user: a git URL is cloned, a local path is
/// copied, into `storage/app/agent-plugins/{user}/{name}`. The package must
/// contain a `kiln.agent-plugin.json` manifest, and the package lives under
/// its manifest name.
///
/// The clone or copy lands in a staging directory first; only a package that
/// passes the install-dir containment check (K6) — on the staged clone and
/// on the final dir after the manifest rename — moves into place, so a
/// failed install leaves no directory and no agent_config entry (K7). A
/// stored host credential reaches the git child only on an exact https host
/// match, via the per-invocation helper on argv and the env-only token
/// pair (K1, K3, K11), and clone failures are sanitized before they reach a
/// person (K8).
pub async fn install_agent_plugin(user: &User, source: &str) -> laravel::Result<AgentPlugin> {
    let dir_name = source
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(source)
        .trim_end_matches(".git")
        .to_owned();

    if dir_name.is_empty()
        || !dir_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        laravel::abort!(422, "couldn't derive a plugin name from {source}");
    }

    let user_base = laravel::config::config()
        .app
        .storage_path(format!("agent-plugins/{}", user.id))
        .display()
        .to_string();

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

    // K6: the base itself is created up front so the containment check can
    // canonicalize it.
    tokio::fs::create_dir_all(&user_base).await?;

    let staging = format!("{user_base}/.{dir_name}.staging");
    tokio::fs::remove_dir_all(&staging).await.ok();

    let installed: laravel::Result<AgentPlugin> = async {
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
                let message = format!("couldn't clone the plugin from {source}: {error}");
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

        let manifest_path = format!("{staging}/kiln.agent-plugin.json");

        let contents = match tokio::fs::read_to_string(&manifest_path).await {
            Ok(contents) => contents,
            Err(_) => laravel::abort!(422, "the plugin at {source} has no kiln.agent-plugin.json"),
        };

        let manifest: crate::support::PluginManifest = serde_json::from_str(&contents)
            .map_err(|error| laravel::Error::msg(format!("bad kiln.agent-plugin.json in {source}: {error}")))?;

        // K6: the manifest name names the final dir, so it must be a plain
        // name — a `..` segment or a path separator refuses the install.
        if manifest.name.is_empty()
            || !manifest
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            laravel::abort!(
                422,
                "the plugin manifest name may only contain letters, digits, `-` and `_`"
            );
        }

        let plugin = AgentPlugin {
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            source: source.to_owned(),
            enabled: true,
        };

        // The package lives under its manifest name, not the source's
        // directory; the rename target is containment-checked like any other
        // install dir.
        let final_dir = plugin.dir(user.id);

        support::git_source::ensure_install_dir_within_base(
            std::path::Path::new(&staging),
            std::path::Path::new(&user_base),
        )?;
        support::git_source::ensure_install_dir_within_base(
            std::path::Path::new(&final_dir),
            std::path::Path::new(&user_base),
        )?;

        tokio::fs::remove_dir_all(&final_dir).await.ok();
        tokio::fs::rename(&staging, &final_dir).await?;

        support::git_source::ensure_install_dir_within_base(
            std::path::Path::new(&final_dir),
            std::path::Path::new(&user_base),
        )?;

        let mut user = user.clone();

        let mut config = AgentConfig::for_user(user.agent_config.as_ref());

        config.plugins.retain(|plugin| plugin.name != manifest.name);
        config.plugins.push(plugin.clone());

        update!(user {
            agent_config: Some(laravel::db::Json(config)),
        })
        .await?;

        Ok(plugin)
    }
    .await;

    if let Err(error) = installed {
        // K7: a failed install leaves no staging directory behind.
        tokio::fs::remove_dir_all(&staging).await.ok();

        return Err(error);
    }

    installed
}

/// Removes an installed agent plugin and its files.
pub async fn uninstall_agent_plugin(user: &User, name: &str) -> laravel::Result<()> {
    let mut user = user.clone();

    let mut config = AgentConfig::for_user(user.agent_config.as_ref());

    let Some(plugin) = config.plugins.iter().find(|plugin| plugin.name == name).cloned() else {
        laravel::abort!(404, "no agent plugin named {name} is installed");
    };

    config.plugins.retain(|plugin| plugin.name != name);

    update!(user {
        agent_config: Some(laravel::db::Json(config)),
    })
    .await?;

    tokio::fs::remove_dir_all(plugin.dir(user.id)).await.ok();

    Ok(())
}
