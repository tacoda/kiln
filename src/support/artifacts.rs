use std::path::{Path, PathBuf};

use laravel::config;

use crate::support::refused;

/// Where a run's artifacts live on disk.
pub fn root(build_id: u64) -> PathBuf {
    let path = config().app.storage_path(format!("artifacts/{build_id}"));

    if path.is_absolute() {
        path
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    }
}

/// One artifact's on-disk path.
pub fn file_path(build_id: u64, job: &str, path: &str) -> PathBuf {
    root(build_id).join(safe_component(job)).join(path)
}

/// Copies the declared files or directories out of the build directory into
/// the run's artifact store. Returns `(relative path, size)` for each file.
pub async fn upload(
    build_id: u64,
    job: &str,
    source: &str,
    declared: &[String],
) -> laravel::Result<Vec<(String, u64)>> {
    let source_root = tokio::fs::canonicalize(source)
        .await
        .map_err(|error| laravel::Error::msg(format!("couldn't read the build directory: {error}")))?;

    let destination = root(build_id).join(safe_component(job));

    let mut uploaded = Vec::new();

    for declared_path in declared {
        let absolute = resolve(&source_root, declared_path).await?;

        let metadata = tokio::fs::metadata(&absolute)
            .await
            .map_err(|error| laravel::Error::msg(format!("artifact {declared_path}: {error}")))?;

        if metadata.is_dir() {
            copy_dir(&source_root, &absolute, &destination, &mut uploaded).await?;
        } else {
            let relative = relative_path(&source_root, &absolute)?;

            copy_file(&absolute, &destination.join(&relative)).await?;

            uploaded.push((relative, metadata.len()));
        }
    }

    Ok(uploaded)
}

/// Reads one declared job output from the build directory.
pub async fn read_text(build_id: u64, path: &str) -> laravel::Result<String> {
    let source_root = tokio::fs::canonicalize(super::build_dir(build_id))
        .await
        .map_err(|error| laravel::Error::msg(format!("couldn't read the build directory: {error}")))?;

    let absolute = resolve(&source_root, path).await?;

    let value = tokio::fs::read_to_string(&absolute)
        .await
        .map_err(|error| laravel::Error::msg(format!("output {path}: {error}")))?;

    Ok(value.trim().to_owned())
}

pub async fn prune(build_id: u64) {
    tokio::fs::remove_dir_all(root(build_id)).await.ok();
}

async fn resolve(source_root: &Path, path: &str) -> laravel::Result<PathBuf> {
    if path.is_empty() || path.starts_with('/') || path.contains("..") {
        return Err(refused(format!(
            "artifact {path:?} must be relative to the build directory and stay inside it"
        ))
        .into());
    }

    let full = source_root.join(path);

    let canonical = tokio::fs::canonicalize(&full)
        .await
        .map_err(|error| laravel::Error::msg(format!("artifact {path}: {error}")))?;

    if !canonical.starts_with(source_root) {
        return Err(refused(format!("artifact {path:?} escapes the build directory")).into());
    }

    Ok(canonical)
}

async fn copy_dir(
    source_root: &Path,
    from: &Path,
    destination: &Path,
    uploaded: &mut Vec<(String, u64)>,
) -> laravel::Result<()> {
    let mut stack = vec![from.to_owned()];

    while let Some(current) = stack.pop() {
        let mut entries = tokio::fs::read_dir(&current).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();

            let kind = entry.file_type().await?;

            if kind.is_dir() {
                stack.push(path);
                continue;
            }

            let canonical = tokio::fs::canonicalize(&path).await?;

            if !canonical.starts_with(source_root) {
                return Err(refused(format!("artifact {} escapes the build directory", path.display())).into());
            }

            let relative = relative_path(source_root, &canonical)?;
            let size = entry.metadata().await?.len();

            copy_file(&canonical, &destination.join(&relative)).await?;

            uploaded.push((relative, size));
        }
    }

    Ok(())
}

async fn copy_file(from: &Path, to: &Path) -> laravel::Result<()> {
    if let Some(parent) = to.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::copy(from, to).await?;

    Ok(())
}

fn relative_path(source_root: &Path, path: &Path) -> laravel::Result<String> {
    path.strip_prefix(source_root)
        .map(|relative| relative.display().to_string())
        .map_err(|error| laravel::Error::msg(format!("artifact path: {error}")))
}

fn safe_component(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect()
}
