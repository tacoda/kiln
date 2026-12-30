use laravel::config;
use laravel::process::Process;
use serde::Serialize;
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

/// Installs the pre-receive hook that keeps the default branch readable only
/// through the browser's landing flow. The web create/import path installs
/// it; the low-level repository factory does not, so tests can seed refs
/// directly. Other branches accept direct pushes from write members.
pub async fn install_default_branch_hook(repository_id: u64) -> laravel::Result<()> {
    let path = std::path::Path::new(&repository_dir(repository_id)).join("hooks/pre-receive");

    tokio::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new("."))).await?;

    let script = r#"#!/bin/sh
default_branch=$(git symbolic-ref --short HEAD 2>/dev/null || echo main)
while read old new ref; do
  if [ "$ref" = "refs/heads/$default_branch" ]; then
    echo "kiln: direct pushes to $default_branch (the default branch) are disabled — open a change request and land it with evidence." >&2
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
/// then has a default branch and a workflow to cut the first change request from.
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

/// Points HEAD at an existing branch, making it the default. The trunk
/// hook and the HTTP push guard both read HEAD at push time, so default-
/// branch protection follows the change without touching the hook.
pub async fn set_default_branch(repository_id: u64, branch: &str) -> laravel::Result<()> {
    if !branch_exists(repository_id, branch).await? {
        return Err(super::refused(format!("the branch '{branch}' does not exist in this repository")).into());
    }

    Process::new(["git", "symbolic-ref", "HEAD", &format!("refs/heads/{branch}")])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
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

/// Cuts a change branch from `start` (a branch or commit, normally the
/// chosen base branch), so creating a change request never requires a
/// pre-existing branch and never assumes the default branch.
pub async fn create_change_branch(repository_id: u64, branch: &str, start: &str) -> laravel::Result<()> {
    Process::new(["git", "branch", branch, start])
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

/// One branch as the Branches surface lists it: the ref's head plus its
/// progress against the default branch.
#[derive(Clone, Serialize)]
pub struct BranchInfo {
    pub name: String,
    pub sha: String,
    pub subject: String,
    pub author: String,
    pub email: String,
    /// Commit date as unix seconds.
    pub date: i64,
    /// Commits the default branch has that this branch lacks.
    pub behind: u64,
    /// Commits this branch has that the default branch lacks.
    pub ahead: u64,
}

/// One commit as the branch detail lists it.
#[derive(Clone, Serialize)]
pub struct CommitInfo {
    pub sha: String,
    pub subject: String,
    pub author: String,
    pub email: String,
    /// Commit date as an ISO 8601 string.
    pub date: String,
}

/// One file at a ref, as `git ls-tree` reports it.
#[derive(Clone, Serialize)]
pub struct RefFile {
    pub path: String,
    pub size: Option<u64>,
}

/// Every branch (`refs/heads/*`) with its head and its ahead/behind counts
/// against the default branch. The default branch's ref may not exist yet in
/// an empty repository; the list is then simply empty.
pub async fn list_branches(repository_id: u64) -> laravel::Result<Vec<BranchInfo>> {
    let default = default_branch(repository_id).await?;

    let result = Process::new([
        "git",
        "for-each-ref",
        "refs/heads",
        "--format=%(refname:short)%00%(objectname)%00%(subject)%00%(authorname)%00%(authoremail)%00%(authordate:unix)",
    ])
    .path(repository_dir(repository_id))
    .run()
    .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    let mut branches = Vec::new();

    for line in result.output().lines() {
        let fields: Vec<&str> = line.split('\0').collect();

        if fields.len() < 6 {
            continue;
        }

        let name = fields[0].to_owned();
        let (behind, ahead) = ahead_behind(repository_id, &default, &name).await?;

        branches.push(BranchInfo {
            sha: fields[1].to_owned(),
            subject: fields[2].to_owned(),
            author: fields[3].to_owned(),
            email: fields[4].to_owned(),
            date: fields[5].trim().parse().unwrap_or(0),
            behind,
            ahead,
            name,
        });
    }

    // Default branch first, then most recent commit activity.
    branches.sort_by_key(|branch| std::cmp::Reverse((branch.name == default, branch.date)));

    Ok(branches)
}

/// `(behind, ahead)` between the default branch and `branch`, from
/// `git rev-list --left-right --count`: left counts commits only in the
/// default, right counts commits only in the branch.
pub async fn ahead_behind(repository_id: u64, default: &str, branch: &str) -> laravel::Result<(u64, u64)> {
    if head_sha(repository_id, default).await?.is_none() {
        let count = count_commits(repository_id, "", branch).await?;

        return Ok((0, count));
    }

    let result = Process::new([
        "git",
        "rev-list",
        "--left-right",
        "--count",
        &format!("{default}...{branch}"),
    ])
    .path(repository_dir(repository_id))
    .run()
    .await?;

    if !result.successful() {
        return Ok((0, 0));
    }

    let output = result.output().to_string();

    let mut parts = output.split_whitespace();

    let behind = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    let ahead = parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);

    Ok((behind, ahead))
}

/// Commits on `branch` that `base` does not have, newest first. An empty
/// `base` lists the branch's whole history.
pub async fn branch_commits(repository_id: u64, base: &str, branch: &str) -> laravel::Result<Vec<CommitInfo>> {
    let range = if base.is_empty() {
        branch.to_owned()
    } else {
        format!("{base}..{branch}")
    };

    let result = Process::new(["git", "log", "--format=%H%x00%an%x00%ae%x00%aI%x00%s", &range])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    let mut commits = Vec::new();

    for line in result.output().lines() {
        let fields: Vec<&str> = line.split('\0').collect();

        if fields.len() < 5 {
            continue;
        }

        commits.push(CommitInfo {
            sha: fields[0].to_owned(),
            author: fields[1].to_owned(),
            email: fields[2].to_owned(),
            date: fields[3].to_owned(),
            subject: fields[4].to_owned(),
        });
    }

    Ok(commits)
}

async fn count_commits(repository_id: u64, base: &str, branch: &str) -> laravel::Result<u64> {
    let range = if base.is_empty() {
        branch.to_owned()
    } else {
        format!("{base}..{branch}")
    };

    let result = Process::new(["git", "rev-list", "--count", &range])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Ok(0);
    }

    Ok(result.output().trim().parse().unwrap_or(0))
}

/// The head commit of a ref, as the branch detail header needs it.
pub async fn head_commit(repository_id: u64, branch: &str) -> laravel::Result<Option<CommitInfo>> {
    let result = Process::new(["git", "log", "-1", "--format=%H%x00%an%x00%ae%x00%aI%x00%s", branch])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Ok(None);
    }

    let output = result.output().to_string();

    let line = output.trim();

    if line.is_empty() {
        return Ok(None);
    }

    let fields: Vec<&str> = line.split('\0').collect();

    if fields.len() < 5 {
        return Ok(None);
    }

    Ok(Some(CommitInfo {
        sha: fields[0].to_owned(),
        author: fields[1].to_owned(),
        email: fields[2].to_owned(),
        date: fields[3].to_owned(),
        subject: fields[4].to_owned(),
    }))
}

/// The files at a ref, recursively, with blob sizes.
pub async fn files_at_ref(repository_id: u64, branch: &str) -> laravel::Result<Vec<RefFile>> {
    let result = Process::new(["git", "ls-tree", "-r", "-l", branch])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();

    for line in result.output().lines() {
        let Some((meta, path)) = line.split_once('\t') else {
            continue;
        };

        let size = meta.split_whitespace().nth(2).and_then(|size| size.parse::<u64>().ok());

        files.push(RefFile {
            path: path.to_owned(),
            size,
        });
    }

    Ok(files)
}

/// The merge base of two refs, when the histories share one.
pub async fn merge_base(repository_id: u64, left: &str, right: &str) -> laravel::Result<Option<String>> {
    match Process::new(["git", "merge-base", left, right])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => Ok(Some(result.output().trim().to_owned())),
        _ => Ok(None),
    }
}

/// The diff of `branch` against `base`, parsed like a worktree diff. With no
/// merge base the whole tree shows as new, diffed against the empty tree.
pub async fn branch_diff(
    repository_id: u64,
    base: &str,
    branch: &str,
) -> laravel::Result<Vec<super::worktree::DiffFile>> {
    let from = match merge_base(repository_id, base, branch).await? {
        Some(merge_base) => merge_base,
        None => empty_tree(repository_id).await?,
    };

    let output = Process::new(["git", "diff", &format!("{from}..{branch}")])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?
        .output()
        .to_string();

    Ok(super::worktree::parse_diff(&output))
}

/// The empty tree's SHA, computed rather than hardcoded.
async fn empty_tree(repository_id: u64) -> laravel::Result<String> {
    let result = Process::new(["git", "hash-object", "-t", "tree", "/dev/null"])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(result.output().trim().to_owned())
}

/// Whether `refs/heads/{branch}` exists.
pub async fn branch_exists(repository_id: u64, branch: &str) -> laravel::Result<bool> {
    match Process::new([
        "git",
        "show-ref",
        "--verify",
        "--quiet",
        &format!("refs/heads/{branch}"),
    ])
    .path(repository_dir(repository_id))
    .run()
    .await
    {
        Ok(result) => Ok(result.successful()),
        Err(_) => Ok(false),
    }
}

/// git's `check-ref-format` rules, so the UI can refuse a name git would
/// refuse anyway — with a message a person can act on.
pub fn validate_branch_name(name: &str) -> Result<(), super::Refusal> {
    if name.is_empty() {
        return Err(super::refused("the branch name is empty"));
    }

    if name == "@" || name == "HEAD" {
        return Err(super::refused(format!(
            "'{name}' is reserved and cannot be a branch name"
        )));
    }

    if name.starts_with('-') {
        return Err(super::refused("the branch name cannot start with a dash"));
    }

    if name.starts_with('/') || name.ends_with('/') || name.ends_with('.') || name.ends_with(".lock") {
        return Err(super::refused("the branch name cannot end with '/', '.', or '.lock'"));
    }

    if name.contains("..") || name.contains("@{") {
        return Err(super::refused("the branch name cannot contain '..' or '@{'"));
    }

    if name
        .chars()
        .any(|c| c.is_control() || matches!(c, ' ' | '~' | '^' | ':' | '?' | '*' | '[' | '\\'))
    {
        return Err(super::refused(
            "the branch name contains a character git forbids (space, ~, ^, :, ?, *, [, backslash, or a control character)",
        ));
    }

    if name.split('/').any(|component| component.starts_with('.')) {
        return Err(super::refused("no part of the branch name may start with a dot"));
    }

    Ok(())
}

/// Creates `refs/heads/{name}` at `start` (a branch or commit). Refuses a
/// duplicate with a clear message instead of git's raw error.
pub async fn create_branch(repository_id: u64, name: &str, start: &str) -> laravel::Result<()> {
    validate_branch_name(name)?;

    if branch_exists(repository_id, name).await? {
        return Err(super::refused(format!("a branch named '{name}' already exists")).into());
    }

    // The start point must resolve to a commit.
    match Process::new([
        "git",
        "rev-parse",
        "--verify",
        "--quiet",
        &format!("{start}^{{commit}}"),
    ])
    .path(repository_dir(repository_id))
    .run()
    .await
    {
        Ok(result) if result.successful() => {}
        _ => return Err(super::refused(format!("'{start}' is not a branch or commit in this repository")).into()),
    }

    Process::new(["git", "branch", name, start])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

/// Deletes `refs/heads/{branch}` only while it still points at `expected_sha`
/// — git's compare-and-swap, so a concurrent push is refused, not dropped.
pub async fn delete_branch_lease(repository_id: u64, branch: &str, expected_sha: &str) -> laravel::Result<()> {
    let result = Process::new(["git", "update-ref", "-d", &format!("refs/heads/{branch}"), expected_sha])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Err(super::refused(format!(
            "the branch '{branch}' changed while you were deleting it — it was not deleted"
        ))
        .into());
    }

    Ok(())
}
