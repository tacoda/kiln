use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Build, ChangeRequest, ChangeRequestState, ConsoleRun, RepositoryPolicy, User};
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

    // The console's captured runs, newest first: every command a person
    // ran in this worktree, its output, and how it ended.
    let console_runs = ConsoleRun::query()
        .filter(ConsoleRun::change_request_id.eq(change_request.id))
        .order_by(ConsoleRun::id.desc())
        .limit(10)
        .get()
        .await?;

    let repository = change_request.repository().first_or_fail().await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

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
            console => query.console,
            console_runs,
            can_write,
        },
    ))
}

#[laravel::query]
pub struct FilesQuery {
    path: Option<String>,
    /// The console run to stream: set by the console's own redirect.
    console: Option<u64>,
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
pub struct ConsoleCommand {
    #[validate(required, max_length(500))]
    command: String,
}

/// Runs one command in the worktree from the browser: the output streams
/// on the page and the log stays on the record. The same trust the
/// workflow steps carry — write access to the repository.
pub async fn console(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<ConsoleCommand>,
) -> laravel::Result<Redirect> {
    authorize_write(&user, &change_request).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(
            crate::support::refused("this change request has already been decided — its worktree is gone").into(),
        );
    }

    let run = create!(ConsoleRun {
        change_request: &change_request,
        user: &*user,
        command: input.command.clone(),
        status: "running".to_owned(),
    })
    .await?;

    crate::jobs::ConsoleRunJob { console_run_id: run.id }.dispatch().await?;

    Ok(Redirect::to(format!(
        "/change-requests/{}/files?console={}",
        change_request.id, run.id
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
