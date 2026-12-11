use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Membership, Role, User};

mod common;

#[laravel::test]
async fn an_admin_adds_and_removes_a_member(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    let teammate = create!(User {
        name: "Teammate",
        email: "teammate@example.com",
        password: "password",
    })
    .await?;

    app.post(format!("/repositories/{}/members", repository.id))
        .acting_as(&owner)
        .form([("email", "teammate@example.com"), ("role", "write")])
        .await
        .assert_redirect();

    let membership = Membership::first_where(Membership::repository_id.eq(repository.id))
        .await?
        .unwrap();
    assert_eq!(membership.user_id, teammate.id);
    assert_eq!(membership.role, Role::Write);

    app.get(format!("/repositories/{}", repository.id))
        .acting_as(&teammate)
        .await
        .assert_ok();

    app.post(format!("/repositories/{}/members/delete", repository.id))
        .acting_as(&owner)
        .form([("user_id", teammate.id.to_string())])
        .await
        .assert_redirect();

    assert!(
        Membership::query()
            .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(teammate.id))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn a_write_member_cannot_manage_members(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let owner = repository.user().first_or_fail().await?;

    let teammate = create!(User {
        name: "Teammate",
        email: "teammate@example.com",
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: teammate.id,
        role: Role::Write,
    })
    .await?;

    app.post(format!("/repositories/{}/members", repository.id))
        .acting_as(&teammate)
        .form([("email", "owner@example.com"), ("role", "admin")])
        .await
        .assert_status(403);

    let _ = owner;

    Ok(())
}
