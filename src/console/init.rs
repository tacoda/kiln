use laravel::console::{Console, command};
use laravel::process::Process;

use crate::models::Repository;
use crate::support;

/// Writes a starter `.kiln/workflows/ci.yml` into a repository's trunk, with
/// a build job from the given commands and an optional review-agent step.
#[command("kiln:init")]
pub async fn init(
    /// The repository's name or ID.
    repository: String,
    /// Build commands, e.g. `kiln:init kiln-demo "cargo test" "npm run build"`.
    commands: Vec<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    let repository = if let Ok(id) = repository.parse::<u64>() {
        Repository::find_or_fail(id).await?
    } else {
        Repository::first_where(crate::models::Repository::name.eq(&repository))
            .await?
            .ok_or_else(|| laravel::Error::msg(format!("no repository named {repository}")))?
    };

    let branch = support::default_branch(repository.id).await?;

    let work = support::worktree_dir(0).replace("worktrees/0", "init");

    tokio::fs::remove_dir_all(&work).await.ok();

    Process::new([
        "git",
        "clone",
        "--branch",
        &branch,
        &support::repository_dir(repository.id),
        &work,
    ])
    .run()
    .await?
    .ensure_successful()?;

    let mut steps = String::new();

    for command in &commands {
        steps.push_str(&format!("      - run: {command}\n"));
    }

    let workflow = format!(
        "name: CI\non: [push, change_request]\njobs:\n  build:\n    steps:\n{steps}\
      # Optional: dispatch a review agent on every change request.\n\
      # - uses: kiln/agent\n\
      #   with:\n\
      #     prompt: review the diff and comment on findings\n"
    );

    let dir = format!("{work}/.kiln/workflows");

    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(format!("{dir}/ci.yml"), workflow).await?;

    Process::new(["git", "add", "-A"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        "user.email=kiln@localhost",
        "-c",
        "user.name=kiln",
        "commit",
        "-m",
        "Add the starter kiln workflow",
    ])
    .path(&work)
    .run()
    .await?
    .ensure_successful()?;

    Process::new(["git", "push", "origin", &format!("HEAD:{branch}")])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::remove_dir_all(&work).await.ok();

    console.success(format!(
        "Wrote .kiln/workflows/ci.yml to {branch} of {} and pushed it.",
        repository.name
    ));

    Ok(())
}
