use laravel::console::{Console, command};
use laravel::process::Process;

use crate::models::Repository;
use crate::support;

/// Writes a starter `.kiln/workflows/ci.toml` into a repository's default branch, with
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

    let steps: Vec<String> = commands
        .iter()
        .map(|command| format!("{{ run = \"{command}\" }}"))
        .collect();

    let workflow = format!(
        "name = \"CI\"\n\non = [\"push\", \"change_request\"]\n\n[jobs.build]\nsteps = [\n{}\n]\n\
# Optional: dispatch a review agent on every change request.\n\
# [[jobs.review.steps]]\n\
# uses = \"kiln/agent\"\n\
# with = {{ prompt = \"review the changes and comment on findings\" }}\n",
        steps.join(",\n"),
    );

    let dir = format!("{work}/.kiln/workflows");

    tokio::fs::create_dir_all(&dir).await?;
    tokio::fs::write(format!("{dir}/ci.toml"), workflow).await?;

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
        "Wrote .kiln/workflows/ci.toml to {branch} of {} and pushed it.",
        repository.name
    ));

    Ok(())
}
