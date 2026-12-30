use laravel::model::create;
use laravel::testing::prelude::*;

mod common;

/// Repository tabs live in the URL (`?tab=...`), so every one is a deep link
/// that loads the same page; the default view loads without a query.
#[laravel::test]
async fn repository_tabs_are_url_backed_deep_links(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see(r#""builds":"#);

    for tab in [
        "changes",
        "issues",
        "runs",
        "workflows",
        "deploys",
        "members",
        "branches",
        "mirror",
    ] {
        app.get(format!("/repositories/{}?tab={}", repository.id, tab))
            .acting_as(&owner)
            .await
            .assert_ok();
    }

    Ok(())
}

/// The change request page header reads the repository and the author from one
/// page load, and the Runs tab is a deep link on the same route.
#[laravel::test]
async fn change_request_header_carries_repository_and_author(app: Application) -> laravel::Result<()> {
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
        .form([("title", "Navigation header")])
        .await
        .assert_redirect();

    let change_request =
        app::models::ChangeRequest::first_where(app::models::ChangeRequest::repository_id.eq(repository.id))
            .await?
            .unwrap();

    app.get(format!("/change-requests/{}", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""repository":"#)
        .assert_see(r#""author":"#)
        .assert_see("Navigation header");

    app.get(format!("/change-requests/{}?tab=runs", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok();

    Ok(())
}
