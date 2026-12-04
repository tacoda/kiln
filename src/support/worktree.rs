use laravel::prelude::*;
use laravel::process::Process;

use crate::models::ChangeRequest;
use crate::support::{build_dir, repository_dir, worktree_dir};

/// Everything the browser editor needs, jailed to a change request's
/// worktree: paths never escape it, and writes stay inside it.
pub fn jail(worktree: &str, path: &str) -> laravel::Result<String> {
    laravel::abort_if(path.contains("..") || path.starts_with('/'), 400)?;

    let full = format!("{worktree}/{path}");

    let canonical = std::fs::canonicalize(&full)
        .unwrap_or_else(|_| std::path::PathBuf::from(&full));

    let root = std::fs::canonicalize(worktree)
        .unwrap_or_else(|_| std::path::PathBuf::from(worktree));

    laravel::abort_unless(canonical.starts_with(&root), 400)?;

    Ok(full)
}

/// The worktree's files, as `(path, size, is_text)`, skipping `.git`.
pub async fn files(change_request: &ChangeRequest) -> laravel::Result<Vec<(String, u64, bool)>> {
    let worktree = worktree_dir(change_request.id);

    let mut files = Vec::new();
    let mut stack = vec![worktree.clone()];

    while let Some(current) = stack.pop() {
        let mut reader = match tokio::fs::read_dir(&current).await {
            Ok(reader) => reader,
            Err(_) => continue,
        };

        while let Ok(Some(entry)) = reader.next_entry().await {
            if entry.file_name().to_string_lossy() == ".git" {
                continue;
            }

            if entry.file_type().await.is_ok_and(|kind| kind.is_dir()) {
                stack.push(entry.path().display().to_string());
                continue;
            }

            let relative = entry
                .path()
                .display()
                .to_string()
                .replace(&format!("{worktree}/"), "");

            let size = entry.metadata().await.map(|meta| meta.len()).unwrap_or(0);

            files.push((relative, size, is_text(&entry.path()).await));
        }
    }

    files.sort();

    Ok(files)
}

async fn is_text(path: &std::path::Path) -> bool {
    match tokio::fs::read(path).await {
        Ok(bytes) => !bytes[..bytes.len().min(8000)].contains(&0),
        Err(_) => false,
    }
}

/// Reads one text file from the worktree.
pub async fn read(change_request: &ChangeRequest, path: &str) -> laravel::Result<String> {
    let full = jail(&worktree_dir(change_request.id), path)?;

    match tokio::fs::read_to_string(&full).await {
        Ok(contents) => Ok(contents),
        Err(error) => Err(laravel::abort!(
            409,
            "couldn't read {path}: {error} — is it a text file?"
        )),
    }
}

/// Writes one text file into the worktree, creating parent directories.
pub async fn write(
    change_request: &ChangeRequest,
    path: &str,
    content: &str,
) -> laravel::Result<()> {
    let full = jail(&worktree_dir(change_request.id), path)?;

    if let Some(parent) = std::path::Path::new(&full).parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::write(&full, content).await?;

    Ok(())
}

/// The worktree's git status, one `XY path` line per changed file.
pub async fn status(change_request: &ChangeRequest) -> laravel::Result<Vec<String>> {
    let result = Process::new(["git", "status", "--porcelain"])
        .path(worktree_dir(change_request.id))
        .run()
        .await?
        .ensure_successful()?;

    Ok(result
        .output()
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect())
}

/// Commits everything in the worktree and returns the new tip. The caller
/// fires checks on it.
pub async fn commit(change_request: &ChangeRequest, message: &str) -> laravel::Result<String> {
    let worktree = worktree_dir(change_request.id);

    let changed = status(change_request).await?;

    laravel::abort_if(changed.is_empty(), 409)?;

    Process::new(["git", "add", "-A"])
        .path(&worktree)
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
    .path(&worktree)
    .run()
    .await?
    .ensure_successful()?;

    let tip = Process::new(["git", "rev-parse", "HEAD"])
        .path(&worktree)
        .run()
        .await?
        .ensure_successful()?
        .output()
        .trim()
        .to_owned();

    Ok(tip)
}

/// Fires checks on the change branch at its current tip.
pub async fn fire_checks(change_request: &ChangeRequest) -> laravel::Result<u64> {
    let tip = Process::new(["git", "rev-parse", &change_request.head_branch])
        .path(repository_dir(change_request.repository_id))
        .run()
        .await?
        .ensure_successful()?
        .output()
        .trim()
        .to_owned();

    let build = laravel::model::create!(crate::models::Build {
        repository: &change_request.repository().first_or_fail().await?,
        branch: change_request.head_branch.clone(),
        sha: tip,
        status: crate::models::BuildStatus::Queued,
    })
    .await?;

    crate::jobs::start_pipeline(&build).await?;

    Ok(build.id)
}

/// The worktree's directory for a change request — re-exported for the
/// handler's binary-file downloads.
pub fn dir(change_request: &ChangeRequest) -> String {
    worktree_dir(change_request.id)
}

pub fn repository_dir_of(change_request: &ChangeRequest) -> String {
    repository_dir(change_request.repository_id)
}

pub fn build_dir_of(build_id: u64) -> String {
    build_dir(build_id)
}
