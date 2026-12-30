use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Valid, ValidRequest};

use crate::http::handlers::change_request_presence;
use crate::models::{Build, ChangeRequest, ChangeRequestState, ConsoleRun, RepositoryPolicy, User};
use crate::support;

/// The Files tab: the worktree as a file tree with an editor.
pub async fn show(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    query: Query<FilesQuery>,
) -> laravel::Result<Page> {
    authorize(&user, &change_request).await?;

    let worktree_missing = !support::worktree_exists(&change_request).await;

    let (files, changed, rebasing, conflicts) = if worktree_missing {
        (Vec::new(), Vec::new(), false, Vec::new())
    } else {
        let files = support::worktree_files(&change_request).await?;

        // Reading the selected file happens through the content endpoint so
        // the editor can reload any file without a page visit; the page only
        // needs the tree and the changed list.
        let changed = support::worktree_status(&change_request).await?;

        // A mid-flight rebase owns the worktree: the page says so, names the
        // conflicted files, and offers continue and abort.
        let rebasing = support::rebase_in_progress(&change_request).await?;

        let conflicts = if rebasing {
            support::worktree_conflicts(&change_request).await?
        } else {
            Vec::new()
        };

        (files, changed, rebasing, conflicts)
    };

    let selected = query
        .path
        .clone()
        .or_else(|| files.first().map(|file| file.path.clone()));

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

    // The shared-worktree signals: who else is viewing this worktree right
    // now (expired heartbeats are gone), and who wrote each file last.
    let presence = change_request_presence::active_viewers(&change_request).await?;

    let last_writers = crate::models::WorktreeFileEdit::query()
        .filter(crate::models::WorktreeFileEdit::change_request_id.eq(change_request.id))
        .get()
        .await?
        .into_iter()
        .map(|row| {
            (
                row.path,
                serde_json::json!({
                    "writer": row.writer_name,
                    "at": row.updated_at,
                    "version": row.version,
                }),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();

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
            worktree_missing,
            presence,
            last_writers,
        },
    ))
}

/// Re-attaches the worktree from the change branch when the directory is
/// missing (for example after a storage restore or a partial failure).
pub async fn recreate(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    if support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .is_none()
    {
        return Err(support::refused("the change branch is gone; close this change request").into());
    }

    support::attach_worktree(repository.id, change_request.id, &change_request.head_branch).await?;

    crate::actions::record_journey(
        &repository,
        "change_request.worktree_recreated",
        &format!("recreated the worktree for change request #{}", change_request.number),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(Redirect::to(format!("/change-requests/{}/files", change_request.id)))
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

    ensure_worktree(&change_request).await?;

    let path = query.path.clone().or_abort(400)?;

    let content = support::read_worktree_file(&change_request, &path).await?;
    let version = support::version_of_worktree_file(&change_request, &path).await?;

    Ok(laravel::http::Json(serde_json::json!({
        "path": path,
        "content": content,
        "version": version,
    })))
}

/// The conflict state of one path during a mid-flight rebase: whole-file
/// sides from the unmerged index, the hunks parsed from the marker file,
/// whether the file is binary, and the paths still waiting. Read-only —
/// any signed-in member may look.
pub async fn conflict(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    query: Query<FilesQuery>,
) -> laravel::Result<laravel::http::Json<serde_json::Value>> {
    authorize(&user, &change_request).await?;

    ensure_worktree(&change_request).await?;

    let path = query.path.clone().or_abort(400)?;

    if !support::rebase_in_progress(&change_request).await? {
        return Err(support::refused("no rebase is in progress").into());
    }

    // Path safety first: a traversal attempt is a 400, not a conflict-state 409.
    support::validate_conflict_path(&path)?;

    let remaining = support::worktree_conflicts(&change_request).await?;

    if !remaining.iter().any(|p| p == &path) {
        return Err(support::refused(format!("'{path}' is not a conflicted path right now")).into());
    }

    let detail = support::conflict_detail(&change_request, &path).await?;

    Ok(laravel::http::Json(serde_json::json!({
        "path": detail.path,
        "binary": detail.binary,
        "base": detail.base,
        "ours": detail.ours,
        "theirs": detail.theirs,
        "hunks": detail.hunks,
        "remaining": remaining,
    })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ResolveConflict {
    #[validate(required, max_length(500))]
    path: String,
    #[validate(required, max_length(20))]
    resolution: String,
}

/// Settles one conflicted path and stages it: ours, theirs, both, or a
/// free edit (which is refused while conflict markers remain). Returns the
/// paths still conflicted, so the page can show the remaining count.
pub async fn resolve(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    input: ValidRequest<ResolveConflict>,
) -> laravel::Result<laravel::http::Json<serde_json::Value>> {
    let (input, request) = input.into_parts();

    authorize_write(&user, &change_request).await?;

    ensure_worktree(&change_request).await?;

    // The edited content arrives base64-encoded in the raw JSON body:
    // plain string inputs are trimmed by the framework, and a resolution must
    // preserve the file byte for byte, trailing newline included.
    let encoded = request.json::<serde_json::Value>().ok().and_then(|body| {
        body.get("content_b64")
            .and_then(|value| value.as_str())
            .map(str::to_owned)
    });

    let content = match encoded {
        Some(encoded) => {
            use base64::Engine;

            let bytes = match base64::engine::general_purpose::STANDARD.decode(&encoded) {
                Ok(bytes) => bytes,
                Err(error) => laravel::abort!(400, "content_b64 is not valid base64: {error}"),
            };

            match String::from_utf8(bytes) {
                Ok(content) => Some(content),
                Err(error) => laravel::abort!(400, "content_b64 is not UTF-8: {error}"),
            }
        }
        None => None,
    };

    let remaining =
        support::resolve_worktree_conflict(&change_request, &input.path, &input.resolution, content.as_deref()).await?;

    Ok(laravel::http::Json(serde_json::json!({
        "path": input.path,
        "resolved": true,
        "remaining": remaining,
    })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SavedFile {
    #[validate(required, max_length(500))]
    path: String,
    #[validate(required)]
    content: String,
    /// The content version the editor loaded; a stale one refuses the write
    /// instead of silently clobbering newer content.
    version: Option<String>,
}

/// Saves one worktree file. The commit is a separate, explicit action.
/// A save whose loaded version no longer matches the file on disk is
/// refused (409) with the current version, so the page can offer reload or
/// an explicit overwrite.
pub async fn save(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    input: ValidRequest<SavedFile>,
) -> laravel::Result<laravel::http::Response> {
    let (input, request) = input.into_parts();

    authorize_write(&user, &change_request).await?;

    ensure_worktree(&change_request).await?;

    // Held across the version check and the write, so a concurrent writer
    // cannot slip between them.
    let _write_guard = support::worktree_write_lock(change_request.id).await;

    let current = support::version_of_worktree_file(&change_request, &input.path).await?;

    // A loaded version that no longer matches refuses the write; a client
    // that never loaded one (tests, API scripts) keeps the legacy behavior.
    if let Some(loaded) = &input.version
        && current.as_deref() != Some(loaded.as_str())
    {
        return stale_write_response(&request, &input.path, input.version.clone(), current);
    }

    support::write_worktree_file(&change_request, &input.path, &input.content).await?;

    let version = support::version_of_worktree_file(&change_request, &input.path).await?;

    support::record_worktree_file_writer(&change_request, &input.path, &user.name, Some(user.id), version.clone())
        .await?;

    if request.wants_json() {
        return Ok(laravel::http::Json(serde_json::json!({
            "path": input.path,
            "version": version,
            "saved": true,
        }))
        .into_response());
    }

    Ok(Redirect::to(format!(
        "/change-requests/{}/files?path={}",
        change_request.id,
        urlencode(&input.path)
    ))
    .into_response())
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

    ensure_worktree(&change_request).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(
            crate::support::refused("this change request has already been decided — its worktree is gone").into(),
        );
    }

    let repository = change_request.repository().first_or_fail().await?;

    // The row stores the command already masked: the raw value must never
    // sit at rest in console_runs, not even while the job is still queued.
    // The job carries the raw command as a transient payload field so the
    // shell still runs the original command.
    let redactor = support::Redactor::for_repository(&repository).await?;
    let raw_command = input.command.clone();
    let masked_command = redactor.mask(&raw_command);

    let run = create!(ConsoleRun {
        change_request: &change_request,
        user: &*user,
        command: masked_command,
        status: "running".to_owned(),
    })
    .await?;

    crate::jobs::ConsoleRunJob {
        console_run_id: run.id,
        raw_command,
    }
    .dispatch()
    .await?;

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

/// Creates an empty file in the worktree and opens it. Creation refuses a
/// path that now exists, so a file created outside the editor is not
/// silently replaced by an empty one.
pub async fn store(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    input: ValidRequest<NewFile>,
) -> laravel::Result<laravel::http::Response> {
    let (input, request) = input.into_parts();

    authorize_write(&user, &change_request).await?;

    ensure_worktree(&change_request).await?;

    // Held across the exists check and the write, so a concurrent creator
    // cannot slip between them.
    let _write_guard = support::worktree_write_lock(change_request.id).await;

    if support::version_of_worktree_file(&change_request, &input.path)
        .await?
        .is_some()
    {
        return path_exists_response(&request, &input.path);
    }

    support::write_worktree_file(&change_request, &input.path, "").await?;

    let version = support::version_of_worktree_file(&change_request, &input.path).await?;

    support::record_worktree_file_writer(&change_request, &input.path, &user.name, Some(user.id), version.clone())
        .await?;

    if request.wants_json() {
        return Ok(laravel::http::Json(serde_json::json!({
            "path": input.path,
            "version": version,
            "created": true,
        }))
        .into_response());
    }

    Ok(Redirect::to(format!(
        "/change-requests/{}/files?path={}",
        change_request.id,
        urlencode(&input.path)
    ))
    .into_response())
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

    ensure_worktree(&change_request).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    // The browser commit attributes the committed files to the signed-in user,
    // replacing the name-only rows the commit itself recorded.
    let changed_paths = support::worktree_changed_paths(&change_request).await?;

    let sha = support::commit_worktree_as(&change_request, &input.message, &user.name, &user.email).await?;

    for path in &changed_paths {
        let version = support::version_of_worktree_file(&change_request, path).await?;

        support::record_worktree_file_writer(&change_request, path, &user.name, Some(user.id), version).await?;
    }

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

#[laravel::input]
#[validate(authenticated)]
pub struct RemovedFile {
    #[validate(required, max_length(500))]
    path: String,
    /// The content version the editor loaded; a stale one refuses the delete.
    version: Option<String>,
}

/// Deletes one file from the worktree. A delete whose loaded version no
/// longer matches the file on disk is refused (409) like a stale save.
pub async fn destroy(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    input: ValidRequest<RemovedFile>,
) -> laravel::Result<laravel::http::Response> {
    let (input, request) = input.into_parts();

    authorize_write(&user, &change_request).await?;

    ensure_worktree(&change_request).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    // Held across the version check and the delete, so a concurrent writer
    // cannot slip between them.
    let _write_guard = support::worktree_write_lock(change_request.id).await;

    let current = support::version_of_worktree_file(&change_request, &input.path).await?;

    if let Some(loaded) = &input.version
        && current.as_deref() != Some(loaded.as_str())
    {
        return stale_write_response(&request, &input.path, input.version.clone(), current);
    }

    support::delete_worktree_file(&change_request, &input.path).await?;

    support::forget_worktree_file_writer(&change_request, &input.path).await?;

    if request.wants_json() {
        return Ok(laravel::http::Json(serde_json::json!({
            "path": input.path,
            "deleted": true,
        }))
        .into_response());
    }

    Ok(Redirect::to(format!("/change-requests/{}/files", change_request.id)).into_response())
}

#[laravel::input]
#[validate(authenticated)]
pub struct RenamedFile {
    #[validate(required, max_length(500))]
    path: String,
    #[validate(required, max_length(500))]
    new_path: String,
    /// The content version the editor loaded for the source; a stale one
    /// refuses the rename.
    version: Option<String>,
}

/// Renames one file in the worktree. A rename whose loaded version no longer
/// matches the source on disk is refused (409) like a stale save.
pub async fn rename(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    input: ValidRequest<RenamedFile>,
) -> laravel::Result<laravel::http::Response> {
    let (input, request) = input.into_parts();

    authorize_write(&user, &change_request).await?;

    ensure_worktree(&change_request).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    // Held across the version check and the rename, so a concurrent writer
    // cannot slip between them.
    let _write_guard = support::worktree_write_lock(change_request.id).await;

    let current = support::version_of_worktree_file(&change_request, &input.path).await?;

    if let Some(loaded) = &input.version
        && current.as_deref() != Some(loaded.as_str())
    {
        return stale_write_response(&request, &input.path, input.version.clone(), current);
    }

    support::rename_worktree_file(&change_request, &input.path, &input.new_path).await?;

    support::forget_worktree_file_writer(&change_request, &input.path).await?;

    let version = support::version_of_worktree_file(&change_request, &input.new_path).await?;

    support::record_worktree_file_writer(
        &change_request,
        &input.new_path,
        &user.name,
        Some(user.id),
        version.clone(),
    )
    .await?;

    if request.wants_json() {
        return Ok(laravel::http::Json(serde_json::json!({
            "path": input.new_path,
            "version": version,
            "renamed": true,
        }))
        .into_response());
    }

    Ok(Redirect::to(format!(
        "/change-requests/{}/files?path={}",
        change_request.id,
        urlencode(&input.new_path)
    ))
    .into_response())
}

/// The 409 a stale write gets: a JSON conflict payload carrying both versions
/// for script clients (the Files page), the refusal error for everyone else.
fn stale_write_response(
    request: &Request,
    path: &str,
    loaded: Option<String>,
    current: Option<String>,
) -> laravel::Result<laravel::http::Response> {
    if request.wants_json() {
        let conflict = support::version_conflict(path, loaded, current);

        return Ok(laravel::http::Json(serde_json::json!({
            "message": conflict.message,
            "path": conflict.path,
            "conflict": true,
            "loaded_version": conflict.loaded_version,
            "current_version": conflict.current_version,
        }))
        .with_status(409)
        .into_response());
    }

    Err(support::version_conflict(path, loaded, current).into())
}

/// The 409 file creation gets when the path now exists.
fn path_exists_response(request: &Request, path: &str) -> laravel::Result<laravel::http::Response> {
    let message = format!("{path} already exists — open it, or pick another path");

    if request.wants_json() {
        return Ok(laravel::http::Json(serde_json::json!({
            "message": message,
            "path": path,
            "exists": true,
        }))
        .with_status(409)
        .into_response());
    }

    Err(support::refused(message).into())
}

async fn ensure_worktree(change_request: &ChangeRequest) -> laravel::Result<()> {
    if support::worktree_exists(change_request).await {
        return Ok(());
    }

    Err(
        support::refused("this change's worktree is gone — recreate it from the files tab, or close the request")
            .into(),
    )
}

async fn authorize_write(user: &User, change_request: &ChangeRequest) -> laravel::Result<()> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    repository.ensure_writable()?;

    Ok(())
}

async fn authorize(user: &User, change_request: &ChangeRequest) -> laravel::Result<()> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await
}

fn urlencode(path: &str) -> String {
    path.replace('/', "%2F")
}

use crate::http::handlers::builds;
