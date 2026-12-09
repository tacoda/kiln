use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Build, ChangeRequest, ChangeRequestState, RepositoryPolicy, User};
use crate::support;

/// The Files tab: the worktree as a file tree with an editor.
pub async fn show(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    query: Query<FilesQuery>,
) -> laravel::Result<Page> {
    authorize(&user, &change_request).await?;

    let files = support::worktree_files(&change_request).await?;

    let selected = query
        .path
        .clone()
        .or_else(|| files.first().map(|(path, _, _)| path.clone()));

    // Reading the selected file happens through the content endpoint so the
    // editor can reload any file without a page visit; the page only needs
    // the tree and the changed list.
    let changed = support::worktree_status(&change_request).await?;

    // A mid-flight rebase owns the worktree: the page says so, names the
    // conflicted files, and offers continue and abort.
    let rebasing = support::rebase_in_progress(&change_request).await?;

    let conflicts = if rebasing {
        support::worktree_conflicts(&change_request).await?
    } else {
        Vec::new()
    };

    let repository = change_request.repository().first_or_fail().await?;

    Ok(inertia::render(
        "ChangeRequests/Files",
        props! {
            change_request,
            repository,
            files,
            changed,
            selected,
            rebasing,
            conflicts,
        },
    ))
}

#[laravel::query]
pub struct FilesQuery {
    path: Option<String>,
}

/// The contents of one worktree file, for the editor.
pub async fn content(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    query: Query<FilesQuery>,
) -> laravel::Result<laravel::http::Json<serde_json::Value>> {
    authorize(&user, &change_request).await?;

    let path = query.path.clone().or_abort(400)?;

    let content = support::read_worktree_file(&change_request, &path).await?;

    Ok(laravel::http::Json(serde_json::json!({
        "path": path,
        "content": content,
    })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SavedFile {
    #[validate(required, max_length(500))]
    path: String,
    #[validate(required)]
    content: String,
}

/// Saves one worktree file. The commit is a separate, explicit action.
pub async fn save(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<SavedFile>,
) -> laravel::Result<Redirect> {
    authorize_write(&user, &change_request).await?;

    support::write_worktree_file(&change_request, &input.path, &input.content).await?;

    Ok(Redirect::to(format!(
        "/change-requests/{}/files?path={}",
        change_request.id,
        urlencode(&input.path)
    )))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewFile {
    #[validate(required, max_length(500))]
    path: String,
}

/// Creates an empty file in the worktree and opens it.
pub async fn store(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<NewFile>,
) -> laravel::Result<Redirect> {
    authorize_write(&user, &change_request).await?;

    support::write_worktree_file(&change_request, &input.path, "").await?;

    Ok(Redirect::to(format!(
        "/change-requests/{}/files?path={}",
        change_request.id,
        urlencode(&input.path)
    )))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Committed {
    #[validate(required, max_length(500))]
    message: String,
}

/// Commits the worktree and fires checks on the new tip.
pub async fn commit(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<Committed>,
) -> laravel::Result<Redirect> {
    authorize_write(&user, &change_request).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    let sha = support::commit_worktree(&change_request, &input.message).await?;

    let build_id = support::fire_change_checks(&change_request).await?;

    let build = Build::find_or_fail(build_id).await?;

    let repository = change_request.repository().first_or_fail().await?;

    crate::actions::record_journey(
        &repository,
        "change_request.committed",
        &format!(
            "commits landed on {} as {} — checks firing as firing #{}",
            change_request.head_branch,
            &sha[..7.min(sha.len())],
            build_id
        ),
        Some(&change_request),
        Some(&build),
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(builds::show, &build_id))
}

async fn authorize_write(user: &User, change_request: &ChangeRequest) -> laravel::Result<()> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await
}

async fn authorize(user: &User, change_request: &ChangeRequest) -> laravel::Result<()> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await
}

fn urlencode(path: &str) -> String {
    path.replace('/', "%2F")
}

use crate::http::handlers::builds;
