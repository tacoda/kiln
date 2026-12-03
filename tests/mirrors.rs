use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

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

    let processes = process::fake().with(
        "git push --mirror *",
        "",
    );

    let run = app.workflow(SyncMirror { mirror_id: mirror.id }).await;

    run.assert_completed();

    let mirror = Mirror::find_or_fail(mirror.id).await?;

    assert!(mirror.last_synced_at.is_some());

    processes.assert_ran_where(|push| {
        push.command().contains("x-access-token:secret-token@github.com/tacoda/kiln-demo")
    });

    Ok(())
}
