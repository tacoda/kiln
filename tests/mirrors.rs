use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

use app::jobs::AfterPush;
use app::models::{Forge, Mirror, Repository, User};
use app::workflows::SyncMirror;

#[laravel::test]
async fn syncing_pushes_the_mirror_with_its_token(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    let mirror = create!(Mirror {
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/tacoda/kiln-demo".to_owned(),
        token: "secret-token".to_owned(),
        enabled: true,
    })
    .await?;

    let processes = process::fake().with("git push --mirror *", "");

    let run = app.workflow(SyncMirror { mirror_id: mirror.id }).await;

    run.assert_completed();

    let mirror = Mirror::find_or_fail(mirror.id).await?;

    assert!(mirror.last_synced_at.is_some());

    processes.assert_ran_where(|push| {
        push.command()
            .contains("x-access-token:secret-token@github.com/tacoda/kiln-demo")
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
            ("mirror_remote", "tacoda/kiln-demo"),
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
    assert_eq!(mirror.remote, "tacoda/kiln-demo");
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
        user: &user,
        name: "kiln-demo",
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    app::support::create_repository(repository.id).await?;

    create!(Mirror {
        repository: &repository,
        forge: Forge::Github,
        remote: "github.com/tacoda/kiln-demo".to_owned(),
        token: "secret-token".to_owned(),
        enabled: true,
    })
    .await?;

    let _processes = process::fake().with("git *", "");
    let workflows = laravel::workflow::fake();

    app.job(AfterPush {
        repository_id: repository.id,
    })
    .await
    .assert_succeeded();

    workflows.assert_started::<SyncMirror>();

    Ok(())
}
