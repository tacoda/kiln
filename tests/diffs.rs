use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::ChangeRequest;

mod common;

#[laravel::test]
async fn the_diff_shows_what_the_change_touches(app: Application) -> laravel::Result<()> {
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
        .form([("title", "A diffed change")])
        .await
        .assert_redirect();

    let change_request = ChangeRequest::first_where(ChangeRequest::repository_id.eq(repository.id))
        .await?
        .unwrap();

    // Nothing changed yet: the diff is empty, not an error.
    app.get(format!("/change-requests/{}/diff", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see(r#""files":"#);

    // The author saves a file in the worktree — uncommitted changes show too.
    app.post(format!("/change-requests/{}/files/save", change_request.id))
        .acting_as(&author)
        .form([("path", "docs/notes.md"), ("content", "the kiln runs\n")])
        .await
        .assert_redirect();

    app.get(format!("/change-requests/{}/diff", change_request.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_see("docs\\/notes.md")
        .assert_see(r#""kind":"add","text":"the kiln runs""#);

    Ok(())
}
