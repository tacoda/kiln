use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Repository, User};
use app::support;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/").await.assert_redirect();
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
