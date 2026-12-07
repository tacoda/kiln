use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::Notification;

mod common;

#[laravel::test]
async fn a_notification_also_emails_its_participant(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let member = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: member.id,
        role: app::models::Role::Write,
    })
    .await?;

    let mails = mail::fake();

    app::actions::record_journey(&repository, "firing.passed", "firing #1 passed", None, None, None, None).await?;

    // Both participants hear about it by email; nobody mails themselves.
    mails.assert_sent_where::<app::mail::NotificationMail>(|message| {
        message.has_to("taylor@example.com") && message.mailable().summary == "firing #1 passed"
    });
    mails.assert_sent_where::<app::mail::NotificationMail>(|message| {
        message.has_to("abigail@example.com") && message.mailable().summary == "firing #1 passed"
    });
    mails.assert_sent_times::<app::mail::NotificationMail>(2);

    Ok(())
}

#[laravel::test]
async fn a_system_event_notifies_every_participant(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let member = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: member.id,
        role: app::models::Role::Write,
    })
    .await?;

    // No actor: the kiln itself speaks, so every participant hears it.
    app::actions::record_journey(&repository, "firing.passed", "firing #1 passed", None, None, None, None).await?;

    let owner = repository.user().first_or_fail().await?;

    let owner_notifications = Notification::query()
        .filter(Notification::user_id.eq(owner.id))
        .get()
        .await?;
    assert_eq!(owner_notifications.len(), 1);

    let member_notifications = Notification::query()
        .filter(Notification::user_id.eq(member.id))
        .get()
        .await?;
    assert_eq!(member_notifications.len(), 1);
    assert!(member_notifications[0].read_at.is_none());

    Ok(())
}

#[laravel::test]
async fn an_actor_is_not_notified_of_their_own_event(_app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let member = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: member.id,
        role: app::models::Role::Write,
    })
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app::actions::record_journey(
        &repository,
        "firing.failed",
        "firing #1 failed",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;

    let owner_notifications = Notification::query()
        .filter(Notification::user_id.eq(owner.id))
        .get()
        .await?;
    assert_eq!(owner_notifications.len(), 0);

    let member_notifications = Notification::query()
        .filter(Notification::user_id.eq(member.id))
        .get()
        .await?;
    assert_eq!(member_notifications.len(), 1);

    Ok(())
}

#[laravel::test]
async fn marking_all_read_clears_the_unread_list(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;

    let member = create!(app::models::User {
        name: "Abigail".to_owned(),
        email: "abigail@example.com".to_owned(),
        password: "password",
    })
    .await?;

    create!(app::models::Membership {
        repository_id: repository.id,
        user_id: member.id,
        role: app::models::Role::Write,
    })
    .await?;

    let owner = repository.user().first_or_fail().await?;

    app::actions::record_journey(
        &repository,
        "firing.passed",
        "firing #1 passed",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;

    // The list renders for the member.
    app.get("/notifications").acting_as(&member).await.assert_ok();

    // Marking all read flips every unread notification.
    app.post("/notifications/read-all")
        .acting_as(&member)
        .await
        .assert_redirect();

    let member_notifications = Notification::query()
        .filter(Notification::user_id.eq(member.id))
        .get()
        .await?;
    assert_eq!(member_notifications.len(), 1);
    assert!(member_notifications[0].read_at.is_some());

    Ok(())
}

#[laravel::test]
async fn the_dashboard_renders_the_home_surface(app: Application) -> laravel::Result<()> {
    let (repository, _sha) = common::seed_repository("Taylor", "kiln-demo").await?;
    let owner = repository.user().first_or_fail().await?;

    app::actions::record_journey(
        &repository,
        "change_request.opened",
        "opened the change",
        None,
        None,
        None,
        Some(&owner),
    )
    .await?;

    app.get("/").acting_as(&owner).await.assert_ok();

    Ok(())
}
