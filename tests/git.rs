use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Repository, User};
use app::support;

#[laravel::test]
async fn the_git_bridge_advertises_upload_pack(app: Application) -> laravel::Result<()> {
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

    support::create_repository(repository.id).await?;

    app.get(format!("/git/{}/info/refs?service=git-upload-pack", repository.id))
        .await
        .assert_ok()
        .assert_header(
            "content-type",
            "application/x-git-upload-pack-advertisement",
        );

    Ok(())
}
