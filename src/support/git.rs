use laravel::config;
use laravel::process::Process;
use tokio::sync::Mutex;

/// Filesystem paths for the git data kiln manages on disk. These are absolute
/// paths (anchored at the application's base path) so git commands launched
/// from other working directories can always resolve them.
pub fn repository_dir(repository_id: u64) -> String {
    config()
        .app
        .storage_path(format!("repos/{repository_id}.git"))
        .display()
        .to_string()
}

pub fn build_dir(build_id: u64) -> String {
    config()
        .app
        .storage_path(format!("builds/{build_id}"))
        .display()
        .to_string()
}

pub fn merge_dir(change_request_id: u64) -> String {
    config()
        .app
        .storage_path(format!("merges/{change_request_id}"))
        .display()
        .to_string()
}

/// Serializes bare-repository creation, so concurrent tests (which share this
/// filesystem but not their databases) can't interleave `git init` on the
/// same directory.
static REPOSITORY_CREATION: Mutex<()> = Mutex::const_new(());

pub async fn create_repository(repository_id: u64) -> laravel::Result<()> {
    let _guard = REPOSITORY_CREATION.lock().await;

    let dir = repository_dir(repository_id);

    tokio::fs::remove_dir_all(&dir).await.ok();

    Process::new(["git", "init", "--bare", "--initial-branch=main", &dir])
        .run()
        .await?
        .ensure_successful()?;

    // http-backend refuses anonymous pushes unless `http.receivepack` allows it, and
    // `updateInstead` lets a push to a worktree-checked-out change branch update
    // that worktree instead of being refused.
    Process::new(["git", "--git-dir", &dir, "config", "http.receivepack", "true"])
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "--git-dir",
        &dir,
        "config",
        "receive.denyCurrentBranch",
        "updateInstead",
    ])
    .run()
    .await?
    .ensure_successful()?;

    Ok(())
}

/// Configures a bare repository kiln did not initialize itself, such as an
/// imported one: the smart-HTTP settings and the branch-update behaviour.
pub async fn configure_repository(repository_id: u64) -> laravel::Result<()> {
    let dir = repository_dir(repository_id);

    for (key, value) in [
        ("http.receivepack", "true"),
        ("receive.denyCurrentBranch", "updateInstead"),
    ] {
        Process::new(["git", "--git-dir", &dir, "config", key, value])
            .run()
            .await?
            .ensure_successful()?;
    }

    Ok(())
}

/// Installs the pre-receive hook that keeps the trunk readable only through
/// the browser's landing flow. The web create/import path installs it; the
/// low-level repository factory does not, so tests can seed refs directly.
pub async fn install_trunk_hook(repository_id: u64) -> laravel::Result<()> {
    let path = std::path::Path::new(&repository_dir(repository_id)).join("hooks/pre-receive");

    tokio::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new("."))).await?;

    let script = r#"#!/bin/sh
trunk=$(git symbolic-ref --short HEAD 2>/dev/null || echo main)
while read old new ref; do
  if [ "$ref" = "refs/heads/$trunk" ]; then
    echo "kiln: direct pushes to $trunk are disabled — open a change request and land it with evidence." >&2
    exit 1
  fi
done
exit 0
"#;

    tokio::fs::write(&path, script).await?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let mut permissions = tokio::fs::metadata(&path).await?.permissions();
        permissions.set_mode(0o755);
        tokio::fs::set_permissions(&path, permissions).await?;
    }

    Ok(())
}

/// Seeds a new repository with a first commit: a README and a starter
/// workflow generated from the create form's commands. A browser-only user
/// then has a trunk and a workflow to cut the first change request from.
pub async fn seed_repository(
    repository_id: u64,
    name: &str,
    description: &str,
    commands: &[String],
) -> laravel::Result<()> {
    let work = config()
        .app
        .storage_path(format!("init/{repository_id}"))
        .display()
        .to_string();

    tokio::fs::remove_dir_all(&work).await.ok();

    let result = async {
        Process::new(["git", "clone", &repository_dir(repository_id), &work])
            .run()
            .await?
            .ensure_successful()?;

        let readme = if description.is_empty() {
            format!("# {name}\n")
        } else {
            format!("# {name}\n\n{description}\n")
        };

        tokio::fs::write(std::path::Path::new(&work).join("README.md"), readme).await?;

        let steps = if commands.is_empty() {
            vec!["echo \"no checks configured yet\"".to_owned()]
        } else {
            commands.to_vec()
        };

        let steps = steps
            .iter()
            .map(|command| {
                let quoted = serde_json::to_string(command).unwrap_or_else(|_| "\"\"".to_owned());

                format!("    {{ run = {quoted} }},")
            })
            .collect::<Vec<_>>()
            .join("\n");

        let workflow =
            format!("name = \"CI\"\non = [\"push\", \"change_request\"]\n\n[jobs.build]\nsteps = [\n{steps}\n]\n");

        let workflows = std::path::Path::new(&work).join(".kiln/workflows");
        tokio::fs::create_dir_all(&workflows).await?;
        tokio::fs::write(workflows.join("ci.toml"), workflow).await?;

        Process::new(["git", "add", "-A"])
            .path(&work)
            .run()
            .await?
            .ensure_successful()?;

        Process::new([
            "git",
            "-c",
            "user.name=kiln",
            "-c",
            "user.email=kiln@localhost",
            "commit",
            "-m",
            &format!("Initialize {name}"),
        ])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

        let branch = default_branch(repository_id).await?;

        Process::new(["git", "push", "origin", &format!("HEAD:{branch}")])
            .path(&work)
            .run()
            .await?
            .ensure_successful()?;

        Ok::<_, laravel::Error>(())
    }
    .await;

    tokio::fs::remove_dir_all(&work).await.ok();

    result
}

pub async fn default_branch(repository_id: u64) -> laravel::Result<String> {
    let result = Process::new(["git", "symbolic-ref", "--short", "HEAD"])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(result.output().trim().to_owned())
}

pub async fn head_sha(repository_id: u64, branch: &str) -> laravel::Result<Option<String>> {
    match Process::new(["git", "rev-parse", branch])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => Ok(Some(result.output().trim().to_owned())),
        _ => Ok(None),
    }
}

/// Cuts a change branch from the trunk, so creating a change request never
/// requires a pre-existing branch.
pub async fn create_change_branch(repository_id: u64, branch: &str) -> laravel::Result<()> {
    Process::new(["git", "branch", branch, "HEAD"])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

/// Attaches a worktree for the change branch, under the repository's storage
/// directory.
pub async fn attach_worktree(repository_id: u64, change_request_id: u64, branch: &str) -> laravel::Result<()> {
    let dir = worktree_dir(change_request_id);

    tokio::fs::remove_dir_all(&dir).await.ok();

    Process::new(["git", "worktree", "add", &dir, branch])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

pub async fn remove_worktree(repository_id: u64, change_request_id: u64) -> laravel::Result<()> {
    let dir = worktree_dir(change_request_id);

    Process::new(["git", "worktree", "remove", "--force", &dir])
        .path(repository_dir(repository_id))
        .run()
        .await
        .ok();

    tokio::fs::remove_dir_all(&dir).await.ok();

    Ok(())
}

pub fn worktree_dir(change_request_id: u64) -> String {
    let path = config().app.storage_path(format!("worktrees/{change_request_id}"));

    // `storage_path` follows the configured base path, which may be relative;
    // worktrees must resolve absolutely so git commands that run from other
    // directories can't nest them inside the repository.
    let absolute = if path.is_absolute() {
        path
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };

    absolute.display().to_string()
}

/// Whether `base` is an ancestor of `head` — the fast-forward condition.
pub async fn is_ancestor(repository_id: u64, base: &str, head: &str) -> laravel::Result<bool> {
    match Process::new(["git", "merge-base", "--is-ancestor", base, head])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) => Ok(result.successful()),
        Err(_) => Ok(false),
    }
}

/// Moves a branch ref to `new_sha`, refusing silently when the ref no longer
/// points at `old_sha` (git's own compare-and-swap).
pub async fn update_branch_ref(repository_id: u64, branch: &str, new_sha: &str, old_sha: &str) -> laravel::Result<()> {
    Process::new(["git", "update-ref", &format!("refs/heads/{branch}"), new_sha, old_sha])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

pub async fn delete_branch(repository_id: u64, branch: &str) -> laravel::Result<()> {
    Process::new(["git", "update-ref", "-d", &format!("refs/heads/{branch}")])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

/// The workflow files (`.kiln/workflows/*.toml`) on a branch, as
/// `(path, contents)` pairs, read straight from the bare repository.
pub async fn workflow_files(repository_id: u64, branch: &str) -> laravel::Result<Vec<(String, String)>> {
    let result = Process::new(["git", "ls-tree", "-r", "--name-only", branch, "--", ".kiln/workflows"])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();

    for path in result.output().lines() {
        if !path.ends_with(".toml") {
            continue;
        }

        let content = Process::new(["git", "show", &format!("{branch}:{path}")])
            .path(repository_dir(repository_id))
            .run()
            .await?;

        if content.successful() {
            files.push((path.to_owned(), content.output().into_owned()));
        }
    }

    Ok(files)
}

/// Creates a bare repository when it doesn't exist yet.
pub async fn ensure_repository_dir(repository_id: u64) -> laravel::Result<()> {
    if tokio::fs::metadata(repository_dir(repository_id)).await.is_ok() {
        return Ok(());
    }

    create_repository(repository_id).await
}
