use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Issue, IssueState, Repository, User};

#[laravel::test]
async fn members_file_and_comment_on_issues(app: Application) -> laravel::Result<()> {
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

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&user)
        .form([("title", "The kiln is cold"), ("body", "It won't light.")])
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    assert_eq!(issue.number, 1);
    assert_eq!(issue.state, IssueState::Open);

    app.post(format!("/issues/{}/comments", issue.id))
        .acting_as(&user)
        .form([("body", "Try more fuel.")])
        .await
        .assert_redirect();

    app.get(format!("/issues/{}", issue.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("The kiln is cold")
        .assert_see("Try more fuel.");

    app.put(format!("/issues/{}", issue.id))
        .acting_as(&user)
        .form([("state", "closed")])
        .await
        .assert_redirect();

    let issue = Issue::find_or_fail(issue.id).await?;

    assert_eq!(issue.state, IssueState::Closed);

    Ok(())
}

#[laravel::test]
async fn numbers_count_up_per_repository(app: Application) -> laravel::Result<()> {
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

    for title in ["first", "second"] {
        app.post(format!("/repositories/{}/issues", repository.id))
            .acting_as(&user)
            .form([("title", title)])
            .await
            .assert_redirect();
    }

    assert_eq!(
        Issue::query()
            .filter(Issue::repository_id.eq(repository.id))
            .count()
            .await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn a_read_member_cannot_change_issue_state(app: Application) -> laravel::Result<()> {
    use app::models::{Membership, Role};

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

    app.post(format!("/repositories/{}/issues", repository.id))
        .acting_as(&user)
        .form([("title", "Read only")])
        .await
        .assert_redirect();

    let issue = Issue::first_where(Issue::repository_id.eq(repository.id))
        .await?
        .unwrap();

    let reader = create!(User {
        name: "Reader",
        email: "reader@example.com",
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: reader.id,
        role: Role::Read,
    })
    .await?;

    app.put(format!("/issues/{}", issue.id))
        .acting_as(&reader)
        .form([("state", "closed")])
        .await
        .assert_status(403);

    let issue = Issue::find_or_fail(issue.id).await?;
    assert_eq!(issue.state, IssueState::Open);

    Ok(())
}
