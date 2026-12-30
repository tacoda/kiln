use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{ChangeRequest, Membership, Role, WorktreeFileEdit};
use app::support;

mod common;

/// Opens a change request on the repository as the given user.
async fn open_change_request(
    app: &laravel::Application,
    repository: &app::models::Repository,
    user: &app::models::User,
) -> laravel::Result<ChangeRequest> {
    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(user)
        .form([("title", "Shared worktree")])
        .await
        .assert_redirect();

    Ok(
        ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap(),
    )
}

/// A second person with write access to the repository.
async fn write_member(
    repository: &app::models::Repository,
    name: &str,
    email: &str,
) -> laravel::Result<app::models::User> {
    let user = create!(app::models::User {
        name: name.to_owned(),
        email: email.to_owned(),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role: Role::Write,
    })
    .await?;

    Ok(user)
}

fn encode(path: &str) -> String {
    path.replace('/', "%2F")
}

/// Loads a file's content version the way the editor does.
async fn load_version(
    app: &laravel::Application,
    user: &app::models::User,
    change_request: &ChangeRequest,
    path: &str,
) -> laravel::Result<String> {
    let response = app
        .get(format!(
            "/change-requests/{}/files/content?path={}",
            change_request.id,
            encode(path)
        ))
        .acting_as(user)
        .await;

    response.assert_ok();

    Ok(response.json()["version"].as_str().unwrap().to_owned())
}

async fn last_writer(change_request: &ChangeRequest, path: &str) -> laravel::Result<WorktreeFileEdit> {
    Ok(WorktreeFileEdit::query()
        .filter(WorktreeFileEdit::change_request_id.eq(change_request.id))
        .filter(WorktreeFileEdit::path.eq(path))
        .first()
        .await?
        .expect("a last-writer row exists"))
}

#[laravel::test]
async fn content_responses_carry_a_version_and_a_matching_save_is_not_refused(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    let response = app
        .get(format!(
            "/change-requests/{}/files/content?path=README.md",
            change_request.id
        ))
        .acting_as(&owner)
        .await;

    response.assert_ok().assert_json_path("path", "README.md");

    let version = response.json()["version"].as_str().unwrap().to_owned();
    assert!(!version.is_empty(), "a content version is always present");

    // No false refusal: a save carrying the loaded version succeeds.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md", "content": "# kiln\n\nedited", "version": version }))
        .await
        .assert_ok()
        .assert_json_path("saved", true);

    assert_eq!(
        support::read_worktree_file(&change_request, "README.md").await?,
        "# kiln\n\nedited"
    );

    // The plain form post (no JSON accept, no version) keeps the old redirect.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .form([("path", "README.md"), ("content", "# kiln\n\nagain")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_stale_concurrent_save_is_refused_and_can_reload_or_overwrite(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let other = write_member(&repository, "Abigail", "abigail@example.com").await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    // Two editors load the same version.
    let first = load_version(&app, &owner, &change_request, "README.md").await?;
    let second = load_version(&app, &other, &change_request, "README.md").await?;
    assert_eq!(first, second);

    // The first editor saves; the response carries the new version.
    let saved = app
        .post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md", "content": "from the first editor", "version": first }))
        .await;

    saved.assert_ok();

    let current = saved.json()["version"].as_str().unwrap().to_owned();
    assert_ne!(current, second);

    // The second editor's stale save is refused with the current version.
    let refused = app
        .post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "README.md", "content": "from the second editor", "version": second }))
        .await;

    refused
        .assert_status(409)
        .assert_json_path("conflict", true)
        .assert_json_path("current_version", current.as_str());

    let message = refused.json()["message"].as_str().unwrap().to_owned();
    assert!(
        message.contains("changed on disk since it was opened"),
        "the refusal says what happened: {message}"
    );

    // Nothing was clobbered.
    assert_eq!(
        support::read_worktree_file(&change_request, "README.md").await?,
        "from the first editor"
    );

    // Reload latest: the content endpoint now serves the first editor's
    // bytes at the current version.
    let reloaded = app
        .get(format!(
            "/change-requests/{}/files/content?path=README.md",
            change_request.id
        ))
        .acting_as(&other)
        .await;

    reloaded.assert_ok();
    assert_eq!(reloaded.json()["content"].as_str().unwrap(), "from the first editor");
    assert_eq!(reloaded.json()["version"].as_str().unwrap(), current);

    // Overwrite with my version: sending the current version as the base is
    // the explicit second confirmation and succeeds.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "README.md", "content": "from the second editor", "version": current }))
        .await
        .assert_ok();

    assert_eq!(
        support::read_worktree_file(&change_request, "README.md").await?,
        "from the second editor"
    );

    // A form post with a stale version gets the 409 refusal, not a silent write.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&other)
        .form([
            ("path", "README.md"),
            ("content", "stale form"),
            ("version", "not-the-version"),
        ])
        .await
        .assert_status(409);

    assert_eq!(
        support::read_worktree_file(&change_request, "README.md").await?,
        "from the second editor"
    );

    Ok(())
}

#[laravel::test]
async fn stale_delete_and_rename_are_refused(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let other = write_member(&repository, "Abigail", "abigail@example.com").await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    app.post(format!("/change-requests/{}/files/new", change_request.id))
        .acting_as(&owner)
        .form([("path", "notes.txt")])
        .await
        .assert_redirect();

    let stale = load_version(&app, &owner, &change_request, "notes.txt").await?;

    // The owner edits the file, moving it past the loaded version.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "notes.txt", "content": "v2", "version": stale }))
        .await
        .assert_ok();

    let current = load_version(&app, &other, &change_request, "notes.txt").await?;

    // Stale delete and stale rename are refused.
    app.post(format!("/change-requests/{}/files/delete", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "notes.txt", "version": stale }))
        .await
        .assert_status(409)
        .assert_json_path("conflict", true);

    app.post(format!("/change-requests/{}/files/rename", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "notes.txt", "new_path": "docs/notes.txt", "version": stale }))
        .await
        .assert_status(409)
        .assert_json_path("conflict", true);

    assert!(
        support::worktree_files(&change_request)
            .await?
            .iter()
            .any(|file| file.path == "notes.txt")
    );

    // With the current version, rename then delete both succeed.
    app.post(format!("/change-requests/{}/files/rename", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "notes.txt", "new_path": "docs/notes.txt", "version": current }))
        .await
        .assert_ok()
        .assert_json_path("renamed", true);

    app.post(format!("/change-requests/{}/files/delete", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "docs/notes.txt", "version": current }))
        .await
        .assert_ok()
        .assert_json_path("deleted", true);

    assert!(
        !support::worktree_files(&change_request)
            .await?
            .iter()
            .any(|file| file.path == "docs/notes.txt")
    );

    Ok(())
}

#[laravel::test]
async fn new_file_creation_refuses_a_path_that_now_exists(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    // README.md exists in the seeded worktree.
    app.post(format!("/change-requests/{}/files/new", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md" }))
        .await
        .assert_status(409)
        .assert_json_path("exists", true);

    app.post(format!("/change-requests/{}/files/new", change_request.id))
        .acting_as(&owner)
        .form([("path", "README.md")])
        .await
        .assert_status(409);

    // The file is untouched.
    assert_eq!(
        support::read_worktree_file(&change_request, "README.md").await?,
        "# kiln\n"
    );

    // A fresh path still creates and opens.
    app.post(format!("/change-requests/{}/files/new", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "fresh/note.txt" }))
        .await
        .assert_ok()
        .assert_json_path("created", true);

    Ok(())
}

#[laravel::test]
async fn a_change_made_outside_the_editor_is_caught_by_version_mismatch(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    let loaded = load_version(&app, &owner, &change_request, "README.md").await?;

    // An agent or console command rewrites the file on disk, outside the editor.
    support::write_worktree_file(&change_request, "README.md", "rewritten by a console command").await?;

    let refused = app
        .post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md", "content": "editor bytes", "version": loaded }))
        .await;

    refused.assert_status(409).assert_json_path("conflict", true);

    let message = refused.json()["message"].as_str().unwrap().to_owned();
    assert!(
        message.contains("outside the editor"),
        "the message names the outside change: {message}"
    );

    // The outside change is not clobbered.
    assert_eq!(
        support::read_worktree_file(&change_request, "README.md").await?,
        "rewritten by a console command"
    );

    Ok(())
}

#[laravel::test]
async fn last_writer_metadata_records_saves_and_commits(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;
    let other = write_member(&repository, "Abigail", "abigail@example.com").await?;
    let change_request = open_change_request(&app, &repository, &owner).await?;

    // A save records its writer, user id, and resulting version.
    let loaded = load_version(&app, &owner, &change_request, "README.md").await?;

    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&owner)
        .json(json!({ "path": "README.md", "content": "saved by Taylor", "version": loaded }))
        .await
        .assert_ok();

    let row = last_writer(&change_request, "README.md").await?;
    assert_eq!(row.writer_name, "Taylor");
    assert_eq!(row.user_id, Some(owner.id));
    assert_eq!(
        row.version,
        support::version_of_worktree_file(&change_request, "README.md").await?
    );

    // Another person's save replaces the row.
    let loaded = load_version(&app, &other, &change_request, "README.md").await?;

    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&other)
        .json(json!({ "path": "README.md", "content": "saved by Abigail", "version": loaded }))
        .await
        .assert_ok();

    let row = last_writer(&change_request, "README.md").await?;
    assert_eq!(row.writer_name, "Abigail");
    assert_eq!(row.user_id, Some(other.id));

    // A browser commit attributes the committed file to the signed-in user.
    app.post(format!("/change-requests/{}/files/commit", change_request.id))
        .acting_as(&owner)
        .form([("message", "a browser commit")])
        .await
        .assert_redirect();

    let row = last_writer(&change_request, "README.md").await?;
    assert_eq!(row.writer_name, "Taylor");
    assert_eq!(row.user_id, Some(owner.id));

    Ok(())
}
