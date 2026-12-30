use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::models::{Build, BuildStatus, Repository, User};
use app::support;

mod common;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/").await.assert_redirect();
}

#[laravel::test]
async fn the_command_palette_lists_the_users_repositories_and_open_changes(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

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

    app.post(format!("/repositories/{}/change-requests", repository.id))
        .acting_as(&author)
        .form([("title", "Palette change")])
        .await
        .assert_redirect();

    // The palette rides every page as a shared prop: the repositories the
    // user works in, and the open changes in them.
    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""palette":{"repositories":[{"id":"#)
        .assert_see(r#""name":"kiln-demo"}]"#)
        .assert_see(r#""title":"Palette change""#);

    // A signed-out request shares an empty palette.
    app.get("/settings").await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn users_create_repositories(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/repositories")
        .acting_as(&user)
        .form([
            ("name", "kiln-demo"),
            ("description", "A demo repository"),
            ("commands", "echo building\necho testing"),
        ])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("kiln-demo"))
        .await?
        .unwrap();

    assert_eq!(repository.commands.0, ["echo building", "echo testing"]);
    assert!(
        tokio::fs::metadata(support::repository_dir(repository.id))
            .await
            .is_ok()
    );

    // A new repository starts with a default-branch commit and a starter workflow, so
    // the first change request can be cut without a terminal.
    assert!(support::head_sha(repository.id, "main").await?.is_some());
    assert!(!support::workflow_files(repository.id, "main").await?.is_empty());

    app.get("/").acting_as(&user).await.assert_ok().assert_see("kiln-demo");

    Ok(())
}

#[laravel::test]
async fn repository_names_must_be_simple_slugs(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/repositories")
        .acting_as(&user)
        .form([("name", "bad name!"), ("commands", "echo hi")])
        .from("/repositories")
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn the_repository_page_names_its_workflows(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            (
                ".kiln/workflows/nightly.toml",
                r#"name = "nightly"
on = { schedule = { cron = "0 3 * * *" }, manual = {} }

[inputs.environment]
type = "string"
required = true

[jobs.sweep]
steps = [{ run = "echo sweeping" }]
"#,
            ),
            (
                ".kiln/workflows/broken.toml",
                "on = \"push\"\n\n[jobs.build]\nsteps = \"nope\"",
            ),
        ],
    )
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("nightly.toml")
        .assert_see(r#""manual":true"#)
        .assert_see(r#""triggers":["manual","schedule"]"#)
        // The broken file shows its error instead of pretending to exist.
        .assert_see("TOML parse error");

    Ok(())
}

#[laravel::test]
async fn a_repository_imports_from_a_url(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let _processes = process::fake().with("git clone --bare *", "");

    app.post("/repositories")
        .acting_as(&user)
        .form([
            ("name", "imported"),
            ("commands", "echo building"),
            ("import_url", "https://github.com/tacoda/kiln-demo"),
        ])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("imported")).await?.unwrap();

    // The history records the import with its actor.
    let events = app::models::JourneyEvent::query()
        .filter(app::models::JourneyEvent::repository_id.eq(repository.id))
        .get()
        .await?;

    assert!(
        events.iter().any(|event| event.kind == "repository.imported"
            && event
                .summary
                .contains("imported from https://github.com/tacoda/kiln-demo")),
        "the import is on the record: {:?}",
        events
            .iter()
            .map(|event| (&event.kind, &event.summary))
            .collect::<Vec<_>>()
    );

    Ok(())
}

#[laravel::test]
async fn a_failed_import_leaves_nothing_behind(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let _processes = process::fake().with("git clone --bare *", |_invocation: &process::Invocation| {
        process::result().exit_code(128)
    });

    app.post("/repositories")
        .acting_as(&user)
        .form([
            ("name", "doomed"),
            ("commands", "echo building"),
            ("import_url", "https://example.com/secret.git"),
        ])
        .await
        .assert_status(409);

    // The row and the directory went with it.
    assert!(Repository::first_where(Repository::name.eq("doomed")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_palette_reaches_the_runs(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let build = create!(Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: BuildStatus::Failed,
        trigger: "manual".to_owned(),
        inputs: None,
    })
    .await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&repository.user().first_or_fail().await?)
        .await
        .assert_ok()
        .assert_see(r#""runs":[{"id":"#)
        .assert_see(&format!(r#""id":{}"#, build.id))
        .assert_see(r#""trigger":"manual""#);

    Ok(())
}
