use laravel::model::update;
use laravel::process::Process;

use crate::models::User;
use crate::support::{AgentConfig, AgentPlugin};

/// Installs an agent plugin for a user: a git URL is cloned, a local path is
/// copied, into `storage/app/agent-plugins/{user}/{name}`. The package must
/// contain a `kiln.agent-plugin.json` manifest.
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

    let dir = laravel::config::config()
        .app
        .storage_path(format!("agent-plugins/{}/{dir_name}", user.id))
        .display()
        .to_string();

    tokio::fs::remove_dir_all(&dir).await.ok();

    let is_git_url = source.starts_with("http://")
        || source.starts_with("https://")
        || source.starts_with("git@")
        || source.ends_with(".git");

    if is_git_url {
        Process::new(["git", "clone", "--depth", "1", source, &dir])
            .run()
            .await?
            .ensure_successful()
            .map_err(|error| laravel::Error::msg(format!("couldn't clone the plugin from {source}: {error}")))?;
    } else {
        let source_dir = std::path::Path::new(source);

        if !source_dir.is_dir() {
            laravel::abort!(422, "{source} is neither a git URL nor a local directory");
        }

        copy_dir(source_dir, std::path::Path::new(&dir))?;
    }

    let manifest_path = format!("{dir}/kiln.agent-plugin.json");

    let contents = match tokio::fs::read_to_string(&manifest_path).await {
        Ok(contents) => contents,
        Err(_) => {
            tokio::fs::remove_dir_all(&dir).await.ok();

            laravel::abort!(422, "the plugin at {source} has no kiln.agent-plugin.json");
        }
    };

    let manifest: crate::support::PluginManifest = serde_json::from_str(&contents)
        .map_err(|error| laravel::Error::msg(format!("bad kiln.agent-plugin.json in {source}: {error}")))?;

    let plugin = AgentPlugin {
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        source: source.to_owned(),
        enabled: true,
    };

    // The package lives under its manifest name, not the source's directory.
    let final_dir = plugin.dir(user.id);

    if dir != final_dir {
        tokio::fs::remove_dir_all(&final_dir).await.ok();
        tokio::fs::rename(&dir, &final_dir).await?;
    }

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

fn copy_dir(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;

    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let to_path = to.join(entry.file_name());

        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to_path)?;
        } else {
            std::fs::copy(entry.path(), to_path)?;
        }
    }

    Ok(())
}
