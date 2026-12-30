use laravel::model::create;
use laravel::process::Process;
use laravel::testing::prelude::*;

use app::models::{Build, ChangeRequest};
use app::support;

mod common;

/// A change request mid-conflicted rebase: the base branch moved with a
/// commit that rewrites the same lines the change rewrote, so the rebase
/// stopped on `notes.md`.
struct Conflicted {
    repository: app::models::Repository,
    author: app::models::User,
    change_request: ChangeRequest,
    original_tip: String,
}

/// Commits files onto the base branch (main) and pushes, moving it.
async fn push_main_commit(repository: &app::models::Repository, files: &[(&str, &str)]) -> laravel::Result<()> {
    push_main_commit_bytes(repository, files, &[]).await
}

/// Same, plus raw-byte files for binary content.
async fn push_main_commit_bytes(
    repository: &app::models::Repository,
    text_files: &[(&str, &str)],
    byte_files: &[(&str, &[u8])],
) -> laravel::Result<()> {
    let work = format!("{}-base", common::work_dir(repository.id));

    tokio::fs::remove_dir_all(&work).await.ok();
    tokio::fs::create_dir_all(&work).await?;

    Process::new(["git", "clone", &support::repository_dir(repository.id), "."])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    for (path, contents) in text_files {
        tokio::fs::write(format!("{work}/{path}"), contents).await?;
    }

    for (path, bytes) in byte_files {
        tokio::fs::write(format!("{work}/{path}"), bytes).await?;
    }

    Process::new(["git", "add", "-A"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    Process::new([
        "git",
        "-c",
        "user.email=taylor@kiln.test",
        "-c",
        "user.name=Taylor",
        "commit",
        "-m",
        "base moves",
    ])
    .path(&work)
    .run()
    .await?
    .ensure_successful()?;

    Process::new(["git", "push", "origin", "main"])
        .path(&work)
        .run()
        .await?
        .ensure_successful()?;

    tokio::fs::remove_dir_all(&work).await.ok();

    Ok(())
}

/// A second person with write access to the repository.
async fn write_member(repository: &app::models::Repository) -> laravel::Result<app::models::User> {
    let author = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: author.id,
        role: app::models::Role::Write,
    })
    .await?;

    Ok(author)
}

/// Opens a change request on the repository and commits the given files in
/// its worktree as the change.
async fn open_change_with(
    app: &laravel::Application,
    repository: &app::models::Repository,
    author: &app::models::User,
    files: &[(&str, &str)],
) -> laravel::Result<Conflicted> {
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(author)
        .form([("title", "A change that conflicts")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    for (path, contents) in files {
        support::write_worktree_file(&change_request, path, contents).await?;
    }

    support::commit_worktree_as(&change_request, "the change", "Abigail", "abigail@example.com").await?;

    let original_tip = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    Ok(Conflicted {
        repository: repository.clone(),
        author: author.clone(),
        change_request,
        original_tip,
    })
}

/// Starts the rebase, which must stop mid-flight on a conflict.
async fn start_conflicted_rebase(app: &laravel::Application, conflicted: &Conflicted) -> laravel::Result<()> {
    app.post(format!("/change-requests/{}/rebases", conflicted.change_request.id))
        .acting_as(&conflicted.author)
        .await
        .assert_redirect();

    assert!(support::rebase_in_progress(&conflicted.change_request).await?);

    Ok(())
}

fn encode(path: &str) -> String {
    path.replace('/', "%2F")
}

async fn get_conflict(
    app: &laravel::Application,
    conflicted: &Conflicted,
    path: &str,
) -> laravel::testing::TestResponse {
    app.get(format!(
        "/change-requests/{}/files/conflict?path={}",
        conflicted.change_request.id,
        encode(path)
    ))
    .acting_as(&conflicted.author)
    .await
}

async fn resolve(
    app: &laravel::Application,
    conflicted: &Conflicted,
    path: &str,
    resolution: &str,
    content: Option<&str>,
) -> laravel::testing::TestResponse {
    let mut body = serde_json::json!({ "path": path, "resolution": resolution });
    if let Some(content) = content {
        use base64::Engine;
        body["content_b64"] = serde_json::json!(base64::engine::general_purpose::STANDARD.encode(content));
    }

    app.post(format!(
        "/change-requests/{}/files/resolve",
        conflicted.change_request.id
    ))
    .acting_as(&conflicted.author)
    .json(body)
    .await
}

async fn continue_rebase(app: &laravel::Application, conflicted: &Conflicted) -> laravel::testing::TestResponse {
    app.post(format!(
        "/change-requests/{}/rebases/continue",
        conflicted.change_request.id
    ))
    .acting_as(&conflicted.author)
    .await
}

/// The base file everyone fights over: two distant lines, so a conflict
/// produces two hunks in one file.
const MULTI_HUNK_BASE: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\n";
const MULTI_HUNK_CHANGE: &str = "one-change\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine-change\n";
const MULTI_HUNK_MOVED: &str = "one-base\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine-base\n";

async fn multi_hunk_conflict(app: &laravel::Application) -> laravel::Result<Conflicted> {
    // The file exists on the base branch before the change branches off it.
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    push_main_commit(&repository, &[("notes.md", MULTI_HUNK_BASE)]).await?;

    let author = write_member(&repository).await?;
    let conflicted = open_change_with(app, &repository, &author, &[("notes.md", MULTI_HUNK_CHANGE)]).await?;

    // The base branch moves, rewriting the same two lines differently.
    push_main_commit(&conflicted.repository, &[("notes.md", MULTI_HUNK_MOVED)]).await?;

    start_conflicted_rebase(app, &conflicted).await?;

    Ok(conflicted)
}

#[laravel::test]
async fn conflict_state_lists_sides_hunks_and_remaining(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;
    let cr = &conflicted.change_request;

    let response = get_conflict(&app, &conflicted, "notes.md").await;
    response.assert_ok();

    let body = response.json();
    assert_eq!(body["path"], "notes.md");
    assert_eq!(body["binary"], false);
    assert_eq!(body["remaining"].as_array().unwrap().len(), 1);

    // Whole-file sides come from the unmerged index: mid-rebase, ours is
    // the current (base branch) side and theirs the incoming change.
    assert!(body["ours"].as_str().unwrap().contains("one-base"));
    assert!(body["theirs"].as_str().unwrap().contains("one-change"));
    assert!(body["base"].as_str().unwrap().contains("one\n"));

    // The two distant hunks are parsed separately.
    let hunks = body["hunks"].as_array().unwrap();
    assert_eq!(hunks.len(), 2, "one hunk per conflicted region: {hunks:?}");
    assert!(hunks[0]["ours"].as_str().unwrap().contains("one-base"));
    assert!(hunks[0]["theirs"].as_str().unwrap().contains("one-change"));

    // A path that is not conflicted is refused, not blank.
    get_conflict(&app, &conflicted, "README.md").await.assert_status(409);

    // Outside a rebase there is no conflict state at all.
    let (repository, _sha) = common::seed_repository("Casey", "plain").await?;
    let owner = repository.user().first_or_fail().await?;
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "no rebase")])
        .await
        .assert_redirect();
    let plain = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();
    let response = app
        .get(format!("/change-requests/{}/files/conflict?path=README.md", plain.id))
        .acting_as(&owner)
        .await;
    response.assert_status(409);

    let _ = cr;
    Ok(())
}

#[laravel::test]
async fn resolve_ours_stages_the_file_and_continue_finishes(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;
    let cr = &conflicted.change_request;

    let response = resolve(&app, &conflicted, "notes.md", "ours", None).await;
    response.assert_ok();
    assert_eq!(response.json()["remaining"].as_array().unwrap().len(), 0);

    // The worktree file now carries the ours side, without markers, and the
    // path is staged: git no longer reports it as unmerged.
    let content = support::read_worktree_file(cr, "notes.md").await?;
    assert!(content.contains("one-base"), "ours (current) won: {content}");
    assert!(!content.contains("<<<<<<<"), "markers are gone: {content}");
    assert!(support::worktree_conflicts(cr).await?.is_empty());

    continue_rebase(&app, &conflicted).await.assert_redirect();
    assert!(!support::rebase_in_progress(cr).await?);

    // The branch sits on the moved base and checks fired on the new tip.
    assert!(support::is_ancestor(conflicted.repository.id, "main", &cr.head_branch).await?);
    let firings = Build::query()
        .filter(Build::repository_id.eq(conflicted.repository.id) & Build::branch.eq(&cr.head_branch))
        .count()
        .await?;
    assert!(firings >= 1, "checks fired after the continue");

    Ok(())
}

#[laravel::test]
async fn resolve_both_merges_every_hunk(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;
    let cr = &conflicted.change_request;

    resolve(&app, &conflicted, "notes.md", "both", None).await.assert_ok();

    let content = support::read_worktree_file(cr, "notes.md").await?;
    // Both hunks carry ours then theirs; the plain middle is kept once.
    assert_eq!(
        content, "one-base\none-change\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine-base\nnine-change\n",
        "every hunk merged ours-then-theirs: {content}"
    );

    continue_rebase(&app, &conflicted).await.assert_redirect();
    assert!(!support::rebase_in_progress(cr).await?);

    Ok(())
}

#[laravel::test]
async fn resolve_theirs_takes_the_incoming_side(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;
    let cr = &conflicted.change_request;

    resolve(&app, &conflicted, "notes.md", "theirs", None).await.assert_ok();

    let content = support::read_worktree_file(cr, "notes.md").await?;
    assert!(
        content.contains("one-change") && !content.contains("one-base"),
        "theirs (incoming) won: {content}"
    );

    continue_rebase(&app, &conflicted).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn add_add_conflict_resolves_with_the_incoming_side(app: Application) -> laravel::Result<()> {
    // Both sides create the same new file with different content: an
    // add/add conflict has no base stage.
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-addadd").await?;
    let author = write_member(&repository).await?;
    let conflicted = open_change_with(&app, &repository, &author, &[("NEW.md", "from the change\n")]).await?;
    push_main_commit(&conflicted.repository, &[("NEW.md", "from the base\n")]).await?;
    start_conflicted_rebase(&app, &conflicted).await?;

    let cr = &conflicted.change_request;
    assert_eq!(support::worktree_conflicts(cr).await?, vec!["NEW.md".to_owned()]);

    let response = get_conflict(&app, &conflicted, "NEW.md").await;
    response.assert_ok();
    let body = response.json();
    assert_eq!(body["base"], serde_json::Value::Null, "add/add has no base");
    assert_eq!(body["ours"].as_str().unwrap(), "from the base\n");
    assert_eq!(body["theirs"].as_str().unwrap(), "from the change\n");

    resolve(&app, &conflicted, "NEW.md", "theirs", None).await.assert_ok();
    assert_eq!(support::read_worktree_file(cr, "NEW.md").await?, "from the change\n");

    continue_rebase(&app, &conflicted).await.assert_redirect();
    assert!(!support::rebase_in_progress(cr).await?);

    Ok(())
}

#[laravel::test]
async fn edit_resolution_stages_content_but_refuses_leftover_markers(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;
    let cr = &conflicted.change_request;

    // An edit that still carries a marker is refused, and stages nothing.
    let refused = resolve(
        &app,
        &conflicted,
        "notes.md",
        "edit",
        Some("<<<<<<< HEAD\nstill conflicted\n"),
    )
    .await;
    refused.assert_status(409);
    assert_eq!(support::worktree_conflicts(cr).await?, vec!["notes.md".to_owned()]);

    // A clean edit stages the file; continue then finishes the rebase.
    resolve(&app, &conflicted, "notes.md", "edit", Some("settled by hand\n"))
        .await
        .assert_ok();
    assert_eq!(support::read_worktree_file(cr, "notes.md").await?, "settled by hand\n");
    assert!(support::worktree_conflicts(cr).await?.is_empty());

    continue_rebase(&app, &conflicted).await.assert_redirect();
    assert!(!support::rebase_in_progress(cr).await?);

    Ok(())
}

#[laravel::test]
async fn continue_is_refused_until_every_conflicted_file_is_resolved(app: Application) -> laravel::Result<()> {
    // Two files conflict at once: notes.md arrives on both sides (add/add)
    // and README.md is rewritten on both (modify/modify).
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-two-files").await?;
    let author = write_member(&repository).await?;
    let conflicted = open_change_with(
        &app,
        &repository,
        &author,
        &[
            ("notes.md", MULTI_HUNK_CHANGE),
            ("README.md", "changed by the change\n"),
        ],
    )
    .await?;

    push_main_commit(
        &conflicted.repository,
        &[("notes.md", MULTI_HUNK_MOVED), ("README.md", "moved\n")],
    )
    .await?;

    start_conflicted_rebase(&app, &conflicted).await?;

    let cr = &conflicted.change_request;
    let conflicted_paths = support::worktree_conflicts(cr).await?;
    assert_eq!(conflicted_paths.len(), 2, "both files conflict: {conflicted_paths:?}");

    // Resolve one; the other still blocks the continue, named in the refusal.
    resolve(&app, &conflicted, "notes.md", "ours", None).await.assert_ok();
    assert_eq!(support::worktree_conflicts(cr).await?, vec!["README.md".to_owned()]);

    let refused = continue_rebase(&app, &conflicted).await;
    refused.assert_status(409);
    assert!(support::rebase_in_progress(cr).await?, "the rebase is still mid-flight");

    resolve(&app, &conflicted, "README.md", "theirs", None)
        .await
        .assert_ok();
    continue_rebase(&app, &conflicted).await.assert_redirect();
    assert!(!support::rebase_in_progress(cr).await?);

    Ok(())
}

#[laravel::test]
async fn a_binary_conflict_takes_exactly_one_side(app: Application) -> laravel::Result<()> {
    // A binary file (NUL bytes) exists on the base branch before the change.
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-binary").await?;
    push_main_commit_bytes(&repository, &[], &[("logo.bin", &[0u8, 1, 65])]).await?;

    let author = write_member(&repository).await?;
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "binary change")])
        .await
        .assert_redirect();
    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // The change rewrites the binary file.
    let worktree = support::worktree_dir_of(&change_request);
    tokio::fs::write(format!("{worktree}/logo.bin"), [0u8, 1, 66]).await?;
    support::commit_worktree_as(&change_request, "change the logo", "Abigail", "abigail@example.com").await?;
    let original_tip = support::head_sha(repository.id, &change_request.head_branch)
        .await?
        .unwrap();

    let conflicted = Conflicted {
        repository: repository.clone(),
        author: author.clone(),
        change_request,
        original_tip,
    };

    // The base branch rewrites it again, differently.
    push_main_commit_bytes(&conflicted.repository, &[], &[("logo.bin", &[0u8, 1, 67])]).await?;
    start_conflicted_rebase(&app, &conflicted).await?;

    let cr = &conflicted.change_request;
    let response = get_conflict(&app, &conflicted, "logo.bin").await;
    response.assert_ok();
    let body = response.json();
    assert_eq!(body["binary"], true, "git sees NUL bytes: {body}");
    assert_eq!(body["ours"], serde_json::Value::Null, "binary sides are not text");
    assert_eq!(body["theirs"], serde_json::Value::Null);

    // "both" and "edit" are refused for a binary file.
    resolve(&app, &conflicted, "logo.bin", "both", None)
        .await
        .assert_status(409);
    resolve(&app, &conflicted, "logo.bin", "edit", Some("nope"))
        .await
        .assert_status(409);

    // Choosing ours stages exactly the ours (current/base) bytes.
    resolve(&app, &conflicted, "logo.bin", "ours", None).await.assert_ok();
    let staged = std::fs::read(format!("{}/logo.bin", support::worktree_dir_of(cr)))?;
    assert_eq!(staged, vec![0u8, 1, 67], "the ours bytes landed in the worktree");

    continue_rebase(&app, &conflicted).await.assert_redirect();
    assert!(!support::rebase_in_progress(cr).await?);

    Ok(())
}

#[laravel::test]
async fn abort_after_resolving_restores_the_original_tip(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;
    let cr = &conflicted.change_request;

    resolve(&app, &conflicted, "notes.md", "ours", None).await.assert_ok();

    app.post(format!("/change-requests/{}/rebases/abort", cr.id))
        .acting_as(&conflicted.author)
        .await
        .assert_redirect();

    assert!(!support::rebase_in_progress(cr).await?);
    let tip = support::head_sha(conflicted.repository.id, &cr.head_branch)
        .await?
        .unwrap();
    assert_eq!(tip, conflicted.original_tip, "abort keeps the branch's own tip");

    Ok(())
}

#[laravel::test]
async fn resolve_refuses_paths_that_escape_the_worktree(app: Application) -> laravel::Result<()> {
    let conflicted = multi_hunk_conflict(&app).await?;

    for bad in ["../outside.md", "/etc/passwd", "notes/../notes.md"] {
        get_conflict(&app, &conflicted, bad).await.assert_status(400);
        resolve(&app, &conflicted, bad, "ours", None).await.assert_status(400);
    }

    // An unknown resolution is refused too.
    resolve(&app, &conflicted, "notes.md", "magic", None)
        .await
        .assert_status(409);

    // Nothing was staged by any of those.
    assert_eq!(
        support::worktree_conflicts(&conflicted.change_request).await?,
        vec!["notes.md".to_owned()]
    );

    Ok(())
}

#[laravel::test]
async fn resolve_is_refused_when_no_rebase_is_in_progress(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "no-rebase").await?;
    let owner = repository.user().first_or_fail().await?;

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&owner)
        .form([("title", "plain request")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    app.post(format!("/change-requests/{}/files/resolve", change_request.id))
        .acting_as(&owner)
        .json(serde_json::json!({ "path": "README.md", "resolution": "ours" }))
        .await
        .assert_status(409);

    Ok(())
}

#[test]
fn hunks_parse_and_resolutions_rebuild() {
    let conflicted = "keep\n<<<<<<< HEAD\nours line\n=======\ntheirs line\n>>>>>>> branch\nkeep2\n<<<<<<< HEAD\nours2\n=======\ntheirs2\n>>>>>>> branch\n";

    let hunks = support::parse_conflict_hunks(conflicted);
    assert_eq!(hunks.len(), 2);
    assert_eq!(hunks[0].ours, "ours line\n");
    assert_eq!(hunks[0].theirs, "theirs line\n");

    assert_eq!(
        support::resolved_conflict_content(conflicted, "ours").unwrap(),
        "keep\nours line\nkeep2\nours2\n"
    );
    assert_eq!(
        support::resolved_conflict_content(conflicted, "theirs").unwrap(),
        "keep\ntheirs line\nkeep2\ntheirs2\n"
    );
    assert_eq!(
        support::resolved_conflict_content(conflicted, "both").unwrap(),
        "keep\nours line\ntheirs line\nkeep2\nours2\ntheirs2\n"
    );

    // No markers, no resolution.
    assert!(support::resolved_conflict_content("plain\n", "ours").is_none());
}
