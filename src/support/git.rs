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
    let path = config()
        .app
        .storage_path(format!("worktrees/{change_request_id}"));

    // `storage_path` follows the configured base path, which may be relative;
    // worktrees must resolve absolutely so git commands that run from other
    // directories can't nest them inside the repository.
    let absolute = if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_default()
            .join(path)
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

/// The workflow files (`.kiln/workflows/*.yml`, `.github/workflows/*.yml`)
/// on a branch, as `(path, contents)` pairs, read straight from the bare
/// repository.
pub async fn workflow_files(repository_id: u64, branch: &str) -> laravel::Result<Vec<(String, String)>> {
    let result = Process::new([
        "git",
        "ls-tree",
        "-r",
        "--name-only",
        branch,
        "--",
        ".kiln/workflows",
        ".github/workflows",
    ])
    .path(repository_dir(repository_id))
    .run()
    .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();

    for path in result.output().lines() {
        if !(path.ends_with(".yml") || path.ends_with(".yaml")) {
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
