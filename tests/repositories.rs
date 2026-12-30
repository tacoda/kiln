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
    // user works in, and the open changes in them. Each repository entry
    // also carries its code and history destinations, so the palette reaches
    // them from any page. Those hrefs only exist inside the embedded page
    // JSON, where "/" is escaped as "\/", so the escaped needles match the
    // palette prop and nothing else in the document.
    let palette_code_href = format!(r#""\/repositories\/{}\/code""#, repository.id);
    let palette_history_href = format!(r#""\/repositories\/{}\/history""#, repository.id);

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""palette":{"repositories":[{"id":"#)
        .assert_see(&format!(r#""id":{},"name":"kiln-demo""#, repository.id))
        .assert_see(r#""name":"kiln-demo""#)
        .assert_see(r#""title":"Palette change""#)
        .assert_see_in_order(&[r#""palette":{"repositories":"#, palette_code_href.as_str()])
        .assert_see_in_order(&[r#""palette":{"repositories":"#, palette_history_href.as_str()]);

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

    let dirs_before = common::repository_dirs().await?;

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

    let new_dirs: Vec<_> = common::repository_dirs()
        .await?
        .into_iter()
        .filter(|dir| !dirs_before.contains(dir))
        .collect();
    assert!(
        new_dirs.is_empty(),
        "a failed import left no directory behind: {new_dirs:?}"
    );

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_from_the_new_repository_page(app: Application) {
    app.get("/repositories/new").await.assert_redirect();
}

#[laravel::test]
async fn the_new_repository_page_renders_for_a_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // The focused create/import page lives at its own route and advertises
    // no legacy per-line commands field.
    app.get("/repositories/new")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Repositories/New")
        .url("/repositories/new")
        .missing("commands");

    Ok(())
}

#[laravel::test]
async fn users_create_repositories_from_the_new_page_without_commands(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // The new page's create form sends a name and an optional description;
    // with the starter-workflow box left at its default, no commands field is
    // sent at all.
    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([("name", "kiln-demo"), ("description", "A demo repository")])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("kiln-demo"))
        .await?
        .expect("creating a repository without commands left a row");

    assert_eq!(repository.description.as_deref(), Some("A demo repository"));
    assert!(
        repository.commands.0.is_empty(),
        "the form sent no commands, so none are stored: {:?}",
        repository.commands.0
    );

    // The create seeded a trunk commit holding the README and the starter
    // workflow.
    assert!(
        support::head_sha(repository.id, "main").await?.is_some(),
        "the create seeded a commit on the trunk"
    );

    let readme = common::file_on_branch(repository.id, "main", "README.md")
        .await?
        .expect("the seeded trunk holds a README");
    assert!(
        readme.contains("# kiln-demo"),
        "the README names the repository: {readme}"
    );
    assert!(
        readme.contains("A demo repository"),
        "the README carries the description: {readme}"
    );

    let workflows = support::workflow_files(repository.id, "main").await?;
    let starter = workflows
        .iter()
        .find(|(path, _)| path == ".kiln/workflows/ci.toml")
        .expect("the starter workflow is seeded at .kiln/workflows/ci.toml");
    assert!(
        starter.1.contains("change_request") && starter.1.contains("run = \"echo"),
        "the starter workflow is a clear editable job with a harmless step: {}",
        starter.1
    );

    Ok(())
}

#[laravel::test]
async fn a_create_with_the_starter_workflow_off_seeds_only_the_readme(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([("name", "readme-only"), ("starter_ci", "false")])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("readme-only"))
        .await?
        .expect("creating a repository with the starter workflow off left a row");

    assert!(
        support::head_sha(repository.id, "main").await?.is_some(),
        "the trunk commit exists"
    );
    assert!(
        common::file_on_branch(repository.id, "main", "README.md")
            .await?
            .is_some(),
        "the README is seeded"
    );

    let workflows = support::workflow_files(repository.id, "main").await?;
    assert!(
        workflows.is_empty(),
        "with the starter workflow off, no workflow file is seeded: {workflows:?}"
    );

    Ok(())
}

#[laravel::test]
async fn an_import_from_the_new_page_needs_no_commands(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let _processes = process::fake().with("git clone --bare *", "");

    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([
            ("name", "imported"),
            ("import_url", "https://github.com/tacoda/kiln-demo"),
        ])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("imported"))
        .await?
        .expect("an import without commands left a row");

    assert!(
        tokio::fs::metadata(support::repository_dir(repository.id))
            .await
            .is_ok(),
        "the import cloned into a directory"
    );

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
async fn a_failed_create_leaves_no_row_and_no_directory(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let dirs_before = common::repository_dirs().await?;

    // The seeded first commit's push fails.
    let _processes = process::fake().with("git push origin *", |_invocation: &process::Invocation| {
        process::result().exit_code(1)
    });

    app.post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([("name", "doomed-seed")])
        .await
        .assert_status(409);

    assert!(
        Repository::first_where(Repository::name.eq("doomed-seed"))
            .await?
            .is_none(),
        "a failed create left no row"
    );

    let new_dirs: Vec<_> = common::repository_dirs()
        .await?
        .into_iter()
        .filter(|dir| !dirs_before.contains(dir))
        .collect();
    assert!(
        new_dirs.is_empty(),
        "a failed create left no directory behind: {new_dirs:?}"
    );

    Ok(())
}

#[laravel::test]
async fn a_duplicate_repository_name_is_refused_with_an_inline_error(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    app.post("/repositories")
        .acting_as(&owner)
        .from("/repositories/new")
        .form([("name", "kiln-demo"), ("commands", "echo hi")])
        .await
        .assert_invalid(&["name"]);

    app.assert_database_count("repositories", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_duplicate_name_returns_to_the_new_page_with_the_error_shown_inline(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    // Submitting the taken name from the new page sends the browser back to
    // the form with the error flashed in the session.
    let response = app
        .post("/repositories")
        .acting_as(&owner)
        .from("/repositories/new")
        .form([("name", "kiln-demo")])
        .await;
    response.assert_redirect().assert_invalid(&["name"]);

    // The next visit carries the POST's cookies, and the new page shares the
    // flashed error as its `errors` prop, so the form renders the message
    // inline next to the name field.
    let page = app
        .get("/repositories/new")
        .acting_as(&owner)
        .with_cookies_from(&response)
        .await;
    page.assert_ok()
        .assert_inertia()
        .component("Repositories/New")
        .url("/repositories/new")
        .has("errors.name")
        .satisfies("errors.name", |errors: serde_json::Value| {
            errors.to_string().contains("The name has already been taken.")
        });
    page.assert_see("The name has already been taken.");

    Ok(())
}

#[laravel::test]
async fn an_invalid_name_returns_to_the_new_page_with_the_error_shown_inline(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // A name that is not a simple slug is refused the same way, from the
    // same form.
    let response = app
        .post("/repositories")
        .acting_as(&user)
        .from("/repositories/new")
        .form([("name", "bad name!")])
        .await;
    response.assert_redirect().assert_invalid(&["name"]);

    let page = app
        .get("/repositories/new")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await;
    page.assert_ok()
        .assert_inertia()
        .component("Repositories/New")
        .url("/repositories/new")
        .has("errors.name")
        .satisfies("errors.name", |errors: serde_json::Value| {
            errors.to_string().contains("The name field format is invalid.")
        });
    page.assert_see("The name field format is invalid.");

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
