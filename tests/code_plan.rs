use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::ChangeRequest;

mod common;

async fn seed_change_request_with_sources(
    app: &Application,
) -> laravel::Result<(app::models::Repository, app::models::User, ChangeRequest)> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    // The worktree inherits the default branch, so the sources land on main first.
    common::seed_branch_with_files(
        &repository,
        "main",
        &[
            ("src/main.rs", "mod models;\nmod handlers;\n\nfn main() {}\n"),
            ("src/models/mod.rs", "pub mod user;\n"),
            ("src/models/user.rs", "pub struct User;\n"),
            ("src/handlers/mod.rs", "pub mod users;\n"),
            ("src/handlers/users.rs", "use crate::models::user::User;\n"),
        ],
    )
    .await?;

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
        .form([("title", "Wire the plan")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    Ok((repository, author, change_request))
}

#[laravel::test]
async fn the_plan_maps_modules_and_their_routes(app: Application) -> laravel::Result<()> {
    let (_repository, author, change_request) = seed_change_request_with_sources(&app).await?;

    // The `use crate::` route between the handler and the model is on the
    // plan, read from the JSON props of the Inertia page.
    app.get(format!("/change-requests/{}/plan", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#"["src\/handlers\/users.rs","src\/models\/user.rs"]"#);

    // Saving a file marks it on the plan as part of this change.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&author)
        .form([
            ("path", "src/handlers/users.rs"),
            ("content", "use crate::models::user::User;\n\npub fn touch() {}\n"),
        ])
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}/plan", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""changed":["src\/handlers\/users.rs"]"#);

    // The route a request takes to reach the changed file is on the plan as
    // a walkable path: the entry module wires the handlers, whose users
    // module this change touches.
    app.get(format!("/change-requests/{}/plan", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""paths":[["src\/main.rs","src\/handlers\/mod.rs","src\/handlers\/users.rs"]]"#);

    Ok(())
}
