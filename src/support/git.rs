use laravel::config;
use laravel::process::Process;
use laravel::time::ToSpan;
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

/// Runs `work` while holding the repository-creation mutex, so concurrent
/// creators — web requests and tests alike — serialize on one lock. A creator
/// that needs several locked steps (bare repo, seed commit, hook) runs them
/// inside one call; the mutex is not reentrant.
pub async fn with_repository_creation<F, Fut, T>(work: F) -> laravel::Result<T>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = laravel::Result<T>>,
{
    let _guard = REPOSITORY_CREATION.lock().await;

    work().await
}

pub async fn create_repository(repository_id: u64) -> laravel::Result<()> {
    with_repository_creation(|| create_repository_locked(repository_id)).await
}

/// The bare-repository creation itself, without taking the mutex: callers
/// already holding it via [`with_repository_creation`] use this directly.
pub(crate) async fn create_repository_locked(repository_id: u64) -> laravel::Result<()> {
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

/// The fixed starter workflow seeded when a repository is created without
/// legacy commands and the starter-CI box is on: one clear, editable job with
/// a harmless step.
const STARTER_WORKFLOW: &str = r#"name = "CI"
on = ["push", "change_request"]

# Edit this file to run your real checks — every push and change request
# fires it.
[jobs.build]
steps = [
    { run = "echo \"starter CI — replace this step with your build and tests\"" },
]
"#;

/// The one commit path for every seeder: clone the bare repository, write
/// `files` (path and contents, relative to the root), and push them as the
/// default branch's first commit under `message`. The temporary clone is
/// removed whatever happens.
async fn commit_files_to_default_branch(
    repository_id: u64,
    files: &[(&str, &str)],
    message: &str,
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

        for (path, contents) in files {
            let full = std::path::Path::new(&work).join(path);

            if let Some(parent) = full.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }

            tokio::fs::write(&full, contents).await?;
        }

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
            message,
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

/// Seeds a new repository with a first commit: a README plus a workflow. The
/// workflow comes from the legacy per-line commands when there are any;
/// otherwise the fixed starter CI is seeded when `starter_ci` is on, and no
/// workflow is written at all when it is off. A browser-only user then has a
/// default branch — and usually a workflow — to cut the first change request from.
pub async fn seed_repository(
    repository_id: u64,
    name: &str,
    description: &str,
    commands: &[String],
    starter_ci: bool,
) -> laravel::Result<()> {
    let readme = if description.is_empty() {
        format!("# {name}\n")
    } else {
        format!("# {name}\n\n{description}\n")
    };

    let workflow = if !commands.is_empty() {
        let steps = commands
            .iter()
            .map(|command| {
                let quoted = serde_json::to_string(command).unwrap_or_else(|_| "\"\"".to_owned());

                format!("    {{ run = {quoted} }},")
            })
            .collect::<Vec<_>>()
            .join("\n");

        Some(format!(
            "name = \"CI\"\non = [\"push\", \"change_request\"]\n\n[jobs.build]\nsteps = [\n{steps}\n]\n"
        ))
    } else if starter_ci {
        Some(STARTER_WORKFLOW.to_owned())
    } else {
        None
    };

    let mut files: Vec<(&str, &str)> = vec![("README.md", readme.as_str())];

    if let Some(workflow) = &workflow {
        files.push((".kiln/workflows/ci.toml", workflow.as_str()));
    }

    commit_files_to_default_branch(repository_id, &files, &format!("Initialize {name}")).await
}

/// Seeds a sample repository's default branch with exactly `files` (the
/// sample action's `SAMPLE_FILES`), through the same one commit path as
/// [`seed_repository`].
pub async fn seed_sample_repository(repository_id: u64, files: &[(&str, &str)]) -> laravel::Result<()> {
    commit_files_to_default_branch(repository_id, files, "Seed the sample repository").await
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

/// The temporary branch a duty agent (a `kiln/agent` step with `file = true`)
/// works on before any change request exists: cut from the default branch, it
/// becomes the request's head branch only when the session actually changed
/// files. Keyed by the agent run so two duty agents never share a branch.
pub fn duty_branch(agent_run_id: u64) -> String {
    format!("kiln/agent-{agent_run_id}")
}

/// The temporary worktree a duty agent works in before its work files as a
/// change request, keyed by the agent run so it never collides with a change
/// request's own worktree.
pub fn duty_worktree_dir(agent_run_id: u64) -> String {
    let path = config().app.storage_path(format!("agent-worktrees/{agent_run_id}"));

    // Same absolutizing as `worktree_dir`: git commands run from other
    // directories must resolve the path as-is.
    let absolute = if path.is_absolute() {
        path
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };

    absolute.display().to_string()
}

/// Attaches the duty worktree for `branch` (the duty branch cut from the base).
pub async fn attach_duty_worktree(repository_id: u64, agent_run_id: u64, branch: &str) -> laravel::Result<()> {
    let dir = duty_worktree_dir(agent_run_id);

    tokio::fs::remove_dir_all(&dir).await.ok();

    Process::new(["git", "worktree", "add", &dir, branch])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

/// Removes the duty worktree and its on-disk directory; the branch itself is
/// removed separately by `delete_branch` when the session leaves no change.
pub async fn remove_duty_worktree(repository_id: u64, agent_run_id: u64) -> laravel::Result<()> {
    let dir = duty_worktree_dir(agent_run_id);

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
        format!("refs/heads/{branch}")
    } else {
        format!("refs/heads/{base}..refs/heads/{branch}")
    };

    let result = Process::new(["git", "log", "--format=%H%x00%an%x00%ae%x00%aI%x00%s", &range])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    Ok(parse_commits(&result.output()))
}

/// The `git log --format=%H%x00%an%x00%ae%x00%aI%x00%s` records, parsed.
fn parse_commits(output: &str) -> Vec<CommitInfo> {
    let mut commits = Vec::new();

    for line in output.lines() {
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

    commits
}

/// The most recent commits on a ref, newest first — the commit list the
/// code browser shows for the selected branch.
pub async fn list_commits(repository_id: u64, branch: &str, limit: u32) -> laravel::Result<Vec<CommitInfo>> {
    let result = Process::new([
        "git",
        "log",
        "--format=%H%x00%an%x00%ae%x00%aI%x00%s",
        "-n",
        &limit.to_string(),
        &format!("refs/heads/{branch}"),
    ])
    .path(repository_dir(repository_id))
    .run()
    .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    Ok(parse_commits(&result.output()))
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

    let output = Process::new([
        "git",
        "-c",
        "core.quotePath=false",
        "diff",
        "--no-renames",
        "--no-ext-diff",
        &format!("{from}..{branch}"),
    ])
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

// ---------------------------------------------------------------------------
// Read-only code browsing: trees, blobs, commits, and commit diffs at a ref.
// ---------------------------------------------------------------------------

/// Text blobs larger than this are not rendered inline — the code view offers
/// a download instead of a multi-megabyte page.
pub const MAX_INLINE_TEXT_BYTES: u64 = 1_000_000;

/// One entry of a directory at a ref, as `git ls-tree` reports it.
#[derive(Clone, Serialize)]
pub struct TreeEntry {
    pub name: String,
    /// Full path from the repository root, for links.
    pub path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
}

/// A ref as the read-only code views accept it. Branch rules apply because
/// git enforces them on push, and the name is only ever passed to git as
/// `refs/heads/{name}` — never bare — so it cannot become a git option.
pub fn validate_ref_name(name: &str) -> Result<(), super::Refusal> {
    if name.is_empty() {
        return Err(super::refused("the ref is empty"));
    }

    validate_branch_name(name).map_err(|_| super::refused(format!("'{name}' is not a branch in this repository")))
}

/// A path inside a ref's tree: relative, no `.`/`..` segments, no controls.
/// The empty path is the repository root and is allowed.
pub fn validate_tree_path(path: &str) -> Result<(), super::Refusal> {
    if path.starts_with('/') {
        return Err(super::refused("the path must be relative to the repository root"));
    }

    if path.is_empty() {
        return Ok(());
    }

    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(super::refused(format!(
                "'{path}' is not a valid path in the repository"
            )));
        }

        if segment.chars().any(|c| c.is_control()) {
            return Err(super::refused("the path contains a control character"));
        }
    }

    Ok(())
}

/// The `<rev>:<path>` argument addressing a tree entry, with the branch
/// anchored under `refs/heads/` so no ref name can act as a git option.
fn rev_path(branch: &str, path: &str) -> String {
    if path.is_empty() {
        format!("refs/heads/{branch}:")
    } else {
        format!("refs/heads/{branch}:{path}")
    }
}

/// Resolves a branch name to its head commit, `None` when it does not exist.
pub async fn resolve_branch(repository_id: u64, branch: &str) -> laravel::Result<Option<String>> {
    validate_ref_name(branch)?;

    match Process::new([
        "git",
        "rev-parse",
        "--verify",
        "--quiet",
        &format!("refs/heads/{branch}^{{commit}}"),
    ])
    .path(repository_dir(repository_id))
    .run()
    .await
    {
        Ok(result) if result.successful() => Ok(Some(result.output().trim().to_owned())),
        _ => Ok(None),
    }
}

/// What sits at `path` in `branch`'s tree.
#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RefPathKind {
    Tree,
    Blob,
}

/// Whether `path` is a directory, a file, or missing at `branch`.
pub async fn ref_path_kind(repository_id: u64, branch: &str, path: &str) -> laravel::Result<Option<RefPathKind>> {
    validate_tree_path(path)?;

    match Process::new(["git", "cat-file", "-t", &rev_path(branch, path)])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => Ok(match result.output().trim() {
            "tree" => Some(RefPathKind::Tree),
            "blob" => Some(RefPathKind::Blob),
            _ => None,
        }),
        _ => Ok(None),
    }
}

/// The entries of the directory at `path` in `branch`'s tree. Refuses when
/// the path is not a directory there.
pub async fn tree_at_ref(repository_id: u64, branch: &str, path: &str) -> laravel::Result<Vec<TreeEntry>> {
    validate_tree_path(path)?;

    let result = Process::new(["git", "ls-tree", "-z", "-l", &rev_path(branch, path)])
        .path(repository_dir(repository_id))
        .run()
        .await?;

    if !result.successful() {
        return Err(super::refused(format!("'{path}' is not a directory at '{branch}'")).into());
    }

    let mut entries = Vec::new();

    // `-z` records are NUL-separated and paths are never quoted.
    for record in result.output().split('\0') {
        if record.is_empty() {
            continue;
        }

        let Some((meta, name)) = record.split_once('\t') else {
            continue;
        };

        let mut fields = meta.split_whitespace();

        let _mode = fields.next();
        let kind = fields.next().unwrap_or("");
        let _object = fields.next();
        let size = fields.next().and_then(|size| size.parse::<u64>().ok());

        let is_dir = kind == "tree";

        entries.push(TreeEntry {
            path: if path.is_empty() {
                name.to_owned()
            } else {
                format!("{path}/{name}")
            },
            name: name.to_owned(),
            is_dir,
            size: if is_dir { None } else { size },
        });
    }

    // Directories first, then files, each alphabetically.
    entries.sort_by(|left, right| right.is_dir.cmp(&left.is_dir).then_with(|| left.name.cmp(&right.name)));

    Ok(entries)
}

/// One blob at a ref, ready for the file viewer: its size, whether it is
/// binary, and its text when it is small enough to show inline.
#[derive(Clone, Serialize)]
pub struct BlobAtRef {
    pub size: u64,
    pub binary: bool,
    pub too_large: bool,
    /// `None` for binary or oversized blobs — there is no text to render.
    pub text: Option<String>,
}

/// The blob at `path` in `branch`'s tree, `None` when the path is missing.
pub async fn blob_at_ref(repository_id: u64, branch: &str, path: &str) -> laravel::Result<Option<BlobAtRef>> {
    validate_tree_path(path)?;

    let arg = rev_path(branch, path);

    let size = match Process::new(["git", "cat-file", "-s", &arg])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => result.output().trim().parse::<u64>().unwrap_or(0),
        _ => return Ok(None),
    };

    if size > MAX_INLINE_TEXT_BYTES {
        return Ok(Some(BlobAtRef {
            size,
            binary: false,
            too_large: true,
            text: None,
        }));
    }

    let bytes = Process::new(["git", "cat-file", "blob", &arg])
        .path(repository_dir(repository_id))
        .run()
        .await?
        .ensure_successful()?
        .output_bytes()
        .to_vec();

    // A NUL in the first bytes marks a binary file, same test the worktree
    // browser uses; invalid UTF-8 counts as binary too.
    let binary = bytes[..bytes.len().min(8000)].contains(&0) || std::str::from_utf8(&bytes).is_err();

    let text = if binary {
        None
    } else {
        Some(String::from_utf8_lossy(&bytes).into_owned())
    };

    Ok(Some(BlobAtRef {
        size,
        binary,
        too_large: false,
        text,
    }))
}

/// The raw bytes of the blob at `path`, for downloads. `None` when missing.
pub async fn raw_blob_at_ref(repository_id: u64, branch: &str, path: &str) -> laravel::Result<Option<Vec<u8>>> {
    validate_tree_path(path)?;

    match Process::new(["git", "cat-file", "blob", &rev_path(branch, path)])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => Ok(Some(result.output_bytes().to_vec())),
        _ => Ok(None),
    }
}

/// One commit's full metadata, as the commit page shows it.
#[derive(Clone, Serialize)]
pub struct CommitDetails {
    pub sha: String,
    /// Parent SHAs; empty for the root commit, more than one for a merge.
    pub parents: Vec<String>,
    pub author: String,
    pub email: String,
    /// Author date as an ISO 8601 string.
    pub author_date: String,
    pub committer: String,
    pub committer_email: String,
    /// Committer date as an ISO 8601 string.
    pub committer_date: String,
    pub subject: String,
    pub body: String,
}

/// Resolves a (possibly abbreviated) SHA to a full commit SHA.
pub async fn resolve_commit(repository_id: u64, sha: &str) -> laravel::Result<Option<String>> {
    if sha.is_empty() || sha.len() > 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
        return Ok(None);
    }

    match Process::new(["git", "rev-parse", "--verify", "--quiet", &format!("{sha}^{{commit}}")])
        .path(repository_dir(repository_id))
        .run()
        .await
    {
        Ok(result) if result.successful() => Ok(Some(result.output().trim().to_owned())),
        _ => Ok(None),
    }
}

/// The commit `sha` points at, with its metadata, `None` when it is not a
/// commit in this repository.
pub async fn commit_details(repository_id: u64, sha: &str) -> laravel::Result<Option<CommitDetails>> {
    let Some(full) = resolve_commit(repository_id, sha).await? else {
        return Ok(None);
    };

    // The body is last so its newlines cannot break the NUL-separated fields.
    let result = Process::new([
        "git",
        "show",
        "-s",
        "--format=%H%x00%P%x00%an%x00%ae%x00%aI%x00%cn%x00%ce%x00%cI%x00%s%x00%b",
        &full,
    ])
    .path(repository_dir(repository_id))
    .run()
    .await?;

    if !result.successful() {
        return Ok(None);
    }

    let output = result.output();
    let fields: Vec<&str> = output.split('\0').collect();

    if fields.len() < 10 {
        return Ok(None);
    }

    Ok(Some(CommitDetails {
        sha: fields[0].to_owned(),
        parents: fields[1].split_whitespace().map(str::to_owned).collect(),
        author: fields[2].to_owned(),
        email: fields[3].to_owned(),
        author_date: fields[4].to_owned(),
        committer: fields[5].to_owned(),
        committer_email: fields[6].to_owned(),
        committer_date: fields[7].to_owned(),
        subject: fields[8].to_owned(),
        body: fields[9].trim().to_owned(),
    }))
}

/// The diff of commit `sha` against its first parent. A root commit diffs
/// against the empty tree (everything added); a merge commit diffs against
/// its first parent, so the page always has a well-defined "what changed".
pub async fn commit_diff(repository_id: u64, sha: &str) -> laravel::Result<Vec<super::worktree::DiffFile>> {
    let Some(details) = commit_details(repository_id, sha).await? else {
        return Ok(Vec::new());
    };

    let from = match details.parents.first() {
        Some(parent) => parent.clone(),
        None => empty_tree(repository_id).await?,
    };

    let output = Process::new([
        "git",
        "-c",
        "core.quotePath=false",
        "diff",
        "--no-renames",
        "--no-ext-diff",
        &from,
        &details.sha,
    ])
    .path(repository_dir(repository_id))
    .run()
    .await?
    .ensure_successful()?
    .output()
    .to_string();

    Ok(super::worktree::parse_diff(&output))
}

// ---------------------------------------------------------------------------
// Read-only blame at a ref: which commit last touched each line of a file.
// ---------------------------------------------------------------------------

/// Text blobs larger than this are not blamed — the trace view falls back to
/// the commits-that-touched-this-file list instead of streaming a huge output.
pub const MAX_BLAME_BYTES: u64 = 256_000;

/// The blame of a file is capped at this many lines; larger files report
/// `truncated` and the fallback list carries the rest.
pub const MAX_BLAME_LINES: u64 = 50_000;

/// How many commits the fallback list names.
pub const BLAME_LIST_LIMIT: u32 = 50;

/// One line of a file's blame: the commit that last touched it.
#[derive(Clone, Serialize)]
pub struct BlameLine {
    /// 1-based line number in the file at the ref.
    pub line: u64,
    pub sha: String,
    pub author: String,
    pub email: String,
    /// Author date as an ISO 8601 string.
    pub date: String,
    pub subject: String,
}

/// The blame of one file at a ref, with the concise list of commits that
/// touched it as the fallback. `supported` is false for binary or oversized
/// files, where `reason` says why and `lines` is empty.
#[derive(Clone, Serialize)]
pub struct BlameAtRef {
    pub path: String,
    pub supported: bool,
    pub reason: Option<String>,
    pub truncated: bool,
    pub lines: Vec<BlameLine>,
    /// The commits that touched the file, newest first.
    pub commits: Vec<CommitInfo>,
}

/// The commits that touched `path` on `branch`, newest first, capped at
/// `limit` — the concise blame list.
pub async fn commits_touching_path(
    repository_id: u64,
    branch: &str,
    path: &str,
    limit: u32,
) -> laravel::Result<Vec<CommitInfo>> {
    validate_tree_path(path)?;
    validate_ref_name(branch)?;

    let result = Process::new([
        "git",
        "log",
        "--format=%H%x00%an%x00%ae%x00%aI%x00%s",
        "-n",
        &limit.to_string(),
        &format!("refs/heads/{branch}"),
        "--",
        path,
    ])
    .path(repository_dir(repository_id))
    .timeout(30.seconds())
    .run()
    .await?;

    if !result.successful() {
        return Ok(Vec::new());
    }

    Ok(parse_commits(&result.output()))
}

/// The blame of `path` at `branch`, `None` when the path is not a file there.
/// Read-only, path-validated, ref-anchored, and time-bounded; binary and
/// oversized files come back unsupported with the fallback commit list.
pub async fn blame_at_ref(repository_id: u64, branch: &str, path: &str) -> laravel::Result<Option<BlameAtRef>> {
    validate_tree_path(path)?;

    if resolve_branch(repository_id, branch).await?.is_none() {
        return Ok(None);
    }

    if !matches!(
        ref_path_kind(repository_id, branch, path).await?,
        Some(RefPathKind::Blob)
    ) {
        return Ok(None);
    }

    let commits = commits_touching_path(repository_id, branch, path, BLAME_LIST_LIMIT).await?;

    let arg = rev_path(branch, path);

    let size = match Process::new(["git", "cat-file", "-s", &arg])
        .path(repository_dir(repository_id))
        .timeout(30.seconds())
        .run()
        .await
    {
        Ok(result) if result.successful() => result.output().trim().parse::<u64>().unwrap_or(0),
        _ => return Ok(None),
    };

    if size > MAX_BLAME_BYTES {
        return Ok(Some(BlameAtRef {
            path: path.to_owned(),
            supported: false,
            reason: Some(format!("{size} bytes is too large to trace line by line")),
            truncated: false,
            lines: Vec::new(),
            commits,
        }));
    }

    let bytes = Process::new(["git", "cat-file", "blob", &arg])
        .path(repository_dir(repository_id))
        .timeout(30.seconds())
        .run()
        .await?
        .ensure_successful()?
        .output_bytes()
        .to_vec();

    // Same binary test the file viewer uses: a NUL in the first bytes or
    // invalid UTF-8 means there are no lines to trace.
    if bytes[..bytes.len().min(8000)].contains(&0) || std::str::from_utf8(&bytes).is_err() {
        return Ok(Some(BlameAtRef {
            path: path.to_owned(),
            supported: false,
            reason: Some("binary file".to_owned()),
            truncated: false,
            lines: Vec::new(),
            commits,
        }));
    }

    // The ref is anchored under refs/heads/ and the path sits after `--`,
    // so neither can act as a git option.
    let result = Process::new([
        "git",
        "blame",
        "--porcelain",
        &format!("refs/heads/{branch}"),
        "--",
        path,
    ])
    .path(repository_dir(repository_id))
    .timeout(30.seconds())
    .run()
    .await?;

    if !result.successful() {
        return Err(super::refused(format!("'{path}' could not be traced at '{branch}'")).into());
    }

    let (line_shas, truncated) = parse_blame_porcelain(&result.output());

    let mut shas: Vec<&str> = line_shas.iter().map(|(_, sha)| sha.as_str()).collect();
    shas.sort_unstable();
    shas.dedup();

    let metadata = commit_metadata_many(repository_id, &shas).await?;

    let lines = line_shas
        .into_iter()
        .map(|(line, sha)| {
            let (author, email, date, subject) = metadata
                .get(&sha)
                .cloned()
                .unwrap_or_else(|| (String::new(), String::new(), String::new(), String::new()));
            BlameLine {
                line,
                sha,
                author,
                email,
                date,
                subject,
            }
        })
        .collect();

    Ok(Some(BlameAtRef {
        path: path.to_owned(),
        supported: true,
        reason: None,
        truncated,
        lines,
        commits,
    }))
}

/// Parses `git blame --porcelain` output into `(final line number, sha)` pairs.
/// Each line record carries its own sha; parsing stops at the line cap and
/// reports `truncated`. Content lines are tab-prefixed, so only lines that do
/// not start with a tab can be record headers.
fn parse_blame_porcelain(output: &str) -> (Vec<(u64, String)>, bool) {
    let mut pairs = Vec::new();
    let mut truncated = false;

    for line in output.lines() {
        if line.starts_with('\t') {
            continue;
        }

        let fields: Vec<&str> = line.split_whitespace().collect();

        if fields.len() == 4 && fields[0].len() == 40 && fields[0].chars().all(|c| c.is_ascii_hexdigit()) {
            let final_line: u64 = fields[2].parse().unwrap_or(0);
            let count: u64 = fields[3].parse().unwrap_or(1);

            for offset in 0..count {
                if pairs.len() as u64 >= MAX_BLAME_LINES {
                    truncated = true;
                    break;
                }
                pairs.push((final_line + offset, fields[0].to_owned()));
            }
        }
    }

    (pairs, truncated)
}

/// The metadata of many commits at once — `(author, email, ISO date,
/// subject)` per sha — from `git show -s` calls over the distinct shas,
/// chunked so the argv stays small on pathological blame outputs.
async fn commit_metadata_many(
    repository_id: u64,
    shas: &[&str],
) -> laravel::Result<std::collections::HashMap<String, (String, String, String, String)>> {
    let mut map = std::collections::HashMap::new();

    for chunk in shas.chunks(500) {
        let mut args: Vec<&str> = vec!["git", "show", "-s", "--format=%H%x00%an%x00%ae%x00%aI%x00%s"];
        args.extend(chunk.iter().copied());

        let Ok(result) = Process::new(args)
            .path(repository_dir(repository_id))
            .timeout(30.seconds())
            .run()
            .await
        else {
            continue;
        };

        if !result.successful() {
            continue;
        }

        for line in result.output().lines() {
            let fields: Vec<&str> = line.split('\0').collect();

            if fields.len() < 5 {
                continue;
            }

            map.insert(
                fields[0].to_owned(),
                (
                    fields[1].to_owned(),
                    fields[2].to_owned(),
                    fields[3].to_owned(),
                    fields[4].to_owned(),
                ),
            );
        }
    }

    Ok(map)
}
