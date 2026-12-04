use laravel::model::update;
use laravel::process::Process;

use crate::models::User;
use crate::support::{AgentConfig, AgentSkill};

/// Installs an agent skill for a user: a git URL is cloned, a local path is
/// copied, into `storage/app/agent-skills/{user}/{name}`. The skill must
/// contain a `SKILL.md`.
pub async fn install_agent_skill(user: &User, name: &str, source: &str) -> laravel::Result<AgentSkill> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        laravel::abort!(422, "the skill name may only contain letters, digits, `-` and `_`");
    }

    let skill = AgentSkill {
        name: name.to_owned(),
        source: source.to_owned(),
        enabled: true,
    };

    let dir = skill.dir(user.id);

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
            .map_err(|error| laravel::Error::msg(format!("couldn't clone the skill from {source}: {error}")))?;
    } else {
        let source_dir = std::path::Path::new(source);

        if !source_dir.is_dir() {
            laravel::abort!(422, "{source} is neither a git URL nor a local directory");
        }

        copy_dir(source_dir, std::path::Path::new(&dir))?;
    }

    if !tokio::fs::metadata(format!("{dir}/SKILL.md")).await.is_ok() {
        tokio::fs::remove_dir_all(&dir).await.ok();

        laravel::abort!(422, "the skill at {source} has no SKILL.md");
    }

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
