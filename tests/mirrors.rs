use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::jobs::AfterPush;
use app::models::{Forge, Mirror, Repository, User};
use app::workflows::SyncMirror;

#[laravel::test]
async fn syncing_pushes_without_the_token_on_the_command_line(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let mirror = create!(Mirror {
        last_error: None,
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/tacoda/kiln-demo".to_owned(),
        branch: "main".to_owned(),
        token: "secret-token".to_owned(),
        enabled: true,
    })
    .await?;

    let processes = process::fake().with("git push *", "");

    let run = app.workflow(SyncMirror { mirror_id: mirror.id }).await;

    run.assert_completed();

    let mirror = Mirror::find_or_fail(mirror.id).await?;

    assert!(mirror.last_synced_at.is_some());

    // The token rides the process's environment through a credential
    // helper, never the command line, where `ps` would show it.
    processes.assert_ran_where(|push| {
        push.command().contains("https://github.com/tacoda/kiln-demo.git")
            && !push.command().contains("secret-token")
            && push.command().contains("KILN_MIRROR_TOKEN")
            && push.env("KILN_MIRROR_TOKEN") == Some(std::ffi::OsStr::new("secret-token"))
            && push.env("KILN_MIRROR_USER") == Some(std::ffi::OsStr::new("x-access-token"))
    });

    Ok(())
}

#[laravel::test]
async fn creating_a_repository_creates_its_mirror(app: Application) -> laravel::Result<()> {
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
            ("commands", "echo hi"),
            ("mirror_forge", "github"),
            ("mirror_remote", "github.com/tacoda/kiln-demo"),
            ("mirror_token", "secret-token"),
        ])
        .await
        .assert_redirect();

    let repository = Repository::first_where(Repository::name.eq("kiln-demo"))
        .await?
        .unwrap();

    let mirror = Mirror::first_where(Mirror::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(mirror.forge, Forge::Github);
    assert_eq!(mirror.remote, "github.com/tacoda/kiln-demo");
    assert_eq!(&*mirror.token, "secret-token");

    // A repo created without mirror settings stays local.
    app.post("/repositories")
        .acting_as(&user)
        .form([("name", "local-only"), ("commands", "echo hi")])
        .await
        .assert_redirect();

    let local = Repository::first_where(Repository::name.eq("local-only"))
        .await?
        .unwrap();

    assert!(
        Mirror::query()
            .filter(Mirror::repository_id.eq(local.id))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn pushes_start_mirror_syncs(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    app::support::create_repository(repository.id).await?;

    create!(Mirror {
        last_error: None,
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/tacoda/kiln-demo".to_owned(),
        branch: "main".to_owned(),
        token: "secret-token".to_owned(),
        enabled: true,
    })
    .await?;

    let _processes = process::fake().with("git *", "");
    let workflows = laravel::workflow::fake();

    app.job(AfterPush {
        repository_id: repository.id,
        branches: Vec::new(),
    })
    .await
    .assert_succeeded();

    workflows.assert_started::<SyncMirror>();

    Ok(())
}

#[laravel::test]
async fn push_urls_follow_the_forge_conventions(_app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    // One mirror per repository, so each forge gets its own repo row.
    for (forge, remote, expected_url, expected_user) in [
        (
            Forge::Github,
            "github.com/tacoda/kiln-demo",
            "https://github.com/tacoda/kiln-demo.git",
            "x-access-token",
        ),
        (
            Forge::Gitlab,
            "gitlab.com/tacoda/kiln-demo",
            "https://gitlab.com/tacoda/kiln-demo.git",
            "oauth2",
        ),
        (
            Forge::Bitbucket,
            "bitbucket.org/tacoda/kiln-demo",
            "https://bitbucket.org/tacoda/kiln-demo.git",
            "x-token-auth",
        ),
        (
            Forge::Gitea,
            "gitea.example.com/tacoda/kiln-demo",
            "https://gitea.example.com/tacoda/kiln-demo.git",
            "tacoda",
        ),
    ] {
        let repository = create!(Repository {
            archived: false,
            user: &user,
            name: format!("kiln-{:?}-demo", forge).replace('_', "-"),
            commands: (laravel::db::Json(Vec::new())),
        })
        .await?;

        let mirror = create!(Mirror {
            last_error: None,
            repository: &repository,
            forge,
            remote: remote.to_owned(),
            branch: "main".to_owned(),
            token: "t".to_owned(),
            enabled: true,
        })
        .await?;

        assert_eq!(mirror.clean_url(), expected_url);
        assert_eq!(mirror.credential_user(), expected_user);
    }

    Ok(())
}

#[laravel::test]
async fn build_statuses_reach_each_forges_api(_app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let build = create!(app::models::Build {
        repository: &repository,
        branch: "main".to_owned(),
        sha: "abc123def456".to_owned(),
        status: app::models::BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    for (forge, remote, url) in [
        (
            Forge::Github,
            "github.com/tacoda/kiln-demo",
            "https://api.github.com/repos/tacoda/kiln-demo/statuses/abc123def456",
        ),
        (
            Forge::Gitlab,
            "gitlab.com/tacoda/kiln-demo",
            "https://gitlab.com/api/v4/projects/tacoda%2Fkiln-demo/statuses/abc123def456",
        ),
        (
            Forge::Bitbucket,
            "bitbucket.org/tacoda/kiln-demo",
            "https://api.bitbucket.org/2.0/repositories/tacoda/kiln-demo/commit/abc123def456/statuses/build",
        ),
        (
            Forge::Gitea,
            "gitea.example.com/tacoda/kiln-demo",
            "https://gitea.example.com/api/v1/repos/tacoda/kiln-demo/statuses/abc123def456",
        ),
    ] {
        // The status reporter follows the repo's one enabled mirror.
        Mirror::query()
            .filter(Mirror::repository_id.eq(repository.id))
            .delete()
            .await?;

        create!(Mirror {
            last_error: None,
            repository: &repository,
            forge,
            remote: remote.to_owned(),
            branch: "main".to_owned(),
            token: "t".to_owned(),
            enabled: true,
        })
        .await?;

        let http = laravel::http::client::fake();

        app::actions::build_status::report(&build, "success", "build passed").await?;

        http.assert_sent(|request| request.url().contains(url));
    }

    Ok(())
}
