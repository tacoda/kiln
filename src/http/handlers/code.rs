use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::{Repository, RepositoryPolicy, User};
use crate::support;

/// The wildcard route parameter carrying a tree path, slashes included.
#[derive(Deserialize)]
pub struct CodeParams {
    path: String,
}

#[laravel::query]
pub struct CodeQuery {
    /// The branch to browse; empty means the repository's default branch.
    #[serde(rename = "ref")]
    branch: Option<String>,
    /// `raw=1` downloads the file's bytes instead of rendering the page.
    raw: Option<String>,
    /// `trace=1` on a file adds its blame: which commit last touched each line.
    trace: Option<String>,
}

/// Image extensions render inline in the file viewer.
const IMAGE_EXTENSIONS: [&str; 9] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "ico", "avif"];

/// The code browser at the repository root of the selected ref.
pub async fn root(
    user: Authenticated<User>,
    repository: Repository,
    query: Query<CodeQuery>,
) -> laravel::Result<PageOrDownload> {
    render(user, repository, String::new(), query).await
}

/// The code browser at a deep-linkable path of the selected ref: a directory
/// renders its tree, a file renders the viewer, and `?raw=1` on a file
/// downloads its bytes.
pub async fn show(
    user: Authenticated<User>,
    repository: Repository,
    Params(params): Params<CodeParams>,
    query: Query<CodeQuery>,
) -> laravel::Result<PageOrDownload> {
    // Path traversal and absolute paths are refused before git runs.
    laravel::abort_if(
        params.path.starts_with('/') || params.path.split('/').any(|s| s == ".."),
        400,
    )?;

    let path = params.path.trim_start_matches('/').to_owned();

    render(user, repository, path, query).await
}

/// The page or, for `?raw=1` on a file, the download.
pub enum PageOrDownload {
    Page(Box<Page>),
    Download(laravel::http::Response),
}

impl laravel::http::IntoResponse for PageOrDownload {
    fn into_response(self) -> laravel::http::Response {
        match self {
            PageOrDownload::Page(page) => page.into_response(),
            PageOrDownload::Download(response) => response,
        }
    }
}

async fn render(
    user: Authenticated<User>,
    repository: Repository,
    path: String,
    query: Query<CodeQuery>,
) -> laravel::Result<PageOrDownload> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let branch = match &query.branch {
        Some(branch) if !branch.is_empty() => branch.clone(),
        _ => support::default_branch(repository.id).await?,
    };

    // A ref deleted between list and click is a clean refusal, not a 500.
    if support::resolve_branch(repository.id, &branch).await?.is_none() {
        return Err(support::refused(format!(
            "the ref '{branch}' does not exist in this repository — it may have been deleted"
        ))
        .into());
    }

    support::validate_tree_path(&path)?;

    let default_branch = support::default_branch(repository.id).await?;

    let branches: Vec<serde_json::Value> = support::list_branches(repository.id)
        .await?
        .iter()
        .map(|branch| {
            json!({
                "name": branch.name,
                "is_default": branch.name == default_branch,
            })
        })
        .collect();

    let code_url = |path: &str| {
        if path.is_empty() {
            format!("/repositories/{}/code", repository.id)
        } else {
            format!("/repositories/{}/code/{}", repository.id, urlencoding_encode(path))
        }
    };

    let breadcrumbs: Vec<serde_json::Value> = std::iter::once(json!({ "name": branch.clone(), "path": "" }))
        .chain(
            path.split('/')
                .filter(|s| !s.is_empty())
                .scan(String::new(), |acc, segment| {
                    if !acc.is_empty() {
                        acc.push('/');
                    }
                    acc.push_str(segment);
                    Some(json!({ "name": segment, "path": acc.clone() }))
                }),
        )
        .collect();

    match support::ref_path_kind(repository.id, &branch, &path).await? {
        None => Err(support::refused(format!("'{path}' does not exist at '{branch}'")).into()),
        Some(support::RefPathKind::Tree) => {
            let entries = support::tree_at_ref(repository.id, &branch, &path).await?;

            Ok(PageOrDownload::Page(Box::new(inertia::render(
                "Code/Show",
                props! {
                    repository,
                    branch,
                    default_branch,
                    path,
                    breadcrumbs,
                    branches,
                    entries,
                    file => serde_json::Value::Null,
                    blame => serde_json::Value::Null,
                },
            ))))
        }
        Some(support::RefPathKind::Blob) => {
            // The raw download: the blob's bytes as an attachment. The same URL
            // also backs the image preview's <img> tag.
            if matches!(query.raw.as_deref(), Some("1") | Some("true")) {
                let Some(bytes) = support::raw_blob_at_ref(repository.id, &branch, &path).await? else {
                    return Err(support::refused(format!("'{path}' does not exist at '{branch}'")).into());
                };

                let name = path.rsplit('/').next().unwrap_or(&path);

                return Ok(PageOrDownload::Download(
                    laravel::http::Response::new(bytes)
                        .with_header("content-type", content_type_for(&path))
                        .with_header("content-disposition", format!("attachment; filename=\"{name}\"")),
                ));
            }

            let Some(blob) = support::blob_at_ref(repository.id, &branch, &path).await? else {
                return Err(support::refused(format!("'{path}' does not exist at '{branch}'")).into());
            };

            let extension = path.rsplit('.').next().unwrap_or("").to_lowercase();
            let is_image = IMAGE_EXTENSIONS.contains(&extension.as_str());
            let is_markdown = matches!(extension.as_str(), "md" | "markdown");

            // The containing directory's entries, so the file page still
            // shows where it sits.
            let parent = match path.rfind('/') {
                Some(index) => &path[..index],
                None => "",
            };
            let entries = support::tree_at_ref(repository.id, &branch, parent).await?;

            let file = json!({
                "path": path,
                "size": blob.size,
                "binary": blob.binary,
                "too_large": blob.too_large,
                "is_image": is_image,
                "is_markdown": is_markdown,
                "lines": blob.text.as_ref().map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>()),
                "raw_url": format!("{}?ref={}&raw=1", code_url(&path), urlencoding_encode(&branch)),
            });

            // `?trace=1` adds the file's blame, computed only on request:
            // one bounded `git blame --porcelain` against the selected ref.
            let blame = match &query.trace {
                Some(trace) if trace == "1" => match support::blame_at_ref(repository.id, &branch, &path).await? {
                    Some(blame) => {
                        serde_json::to_value(&blame).map_err(|error| laravel::Error::msg(error.to_string()))?
                    }
                    None => serde_json::Value::Null,
                },
                _ => serde_json::Value::Null,
            };

            Ok(PageOrDownload::Page(Box::new(inertia::render(
                "Code/Show",
                props! {
                    repository,
                    branch,
                    default_branch,
                    path,
                    breadcrumbs,
                    branches,
                    entries,
                    file,
                    blame,
                },
            ))))
        }
    }
}

fn content_type_for(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        "md" | "markdown" | "txt" | "rs" | "toml" | "json" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn urlencoding_encode(value: &str) -> String {
    let mut out = String::new();

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }

    out
}
