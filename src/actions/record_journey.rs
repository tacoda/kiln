use laravel::mail;
use laravel::model::{create, update};

use crate::mail::NotificationMail;
use crate::models::{AgentRun, Build, ChangeRequest, JourneyEvent, Notification, Repository, User};

/// Appends one entry to a repository's journey log and writes
/// notifications to everyone party to the change — the actor excepted.
/// Everything kiln does to a change lands here as it happens.
pub async fn record_journey(
    repository: &Repository,
    kind: &str,
    summary: &str,
    change_request: Option<&ChangeRequest>,
    build: Option<&Build>,
    agent_run: Option<&AgentRun>,
    actor: Option<&User>,
) -> laravel::Result<JourneyEvent> {
    let event = create!(JourneyEvent {
        repository,
        change_request_id: change_request.map(|cr| cr.id),
        build_id: build.map(|b| b.id),
        agent_run_id: agent_run.map(|r| r.id),
        user_id: actor.map(|u| u.id),
        kind: kind.to_owned(),
        summary: summary.to_owned(),
    })
    .await?;

    notify_participants(repository, actor, &event).await?;

    Ok(event)
}

/// Everyone party to the repository: the owner plus members.
async fn participants(repository: &Repository) -> laravel::Result<Vec<User>> {
    let owner = repository.user().first_or_fail().await?;

    let mut users = vec![owner];

    let memberships = repository.members().get().await?;

    for membership in memberships {
        if let Some(user) = crate::models::User::find(membership.user_id).await? {
            users.push(user);
        }
    }

    Ok(users)
}

/// Writes one notification per participant except the actor.
async fn notify_participants(
    repository: &Repository,
    actor: Option<&User>,
    event: &JourneyEvent,
) -> laravel::Result<()> {
    for user in participants(repository).await? {
        if actor.is_some_and(|actor| actor.id == user.id) {
            continue;
        }

        create!(Notification {
            user: &user,
            journey_event: event,
        })
        .await?;

        // The same record emails the participant; the mailer's driver
        // decides whether that means the postbox or the log.
        mail::to(&user.email)
            .send(NotificationMail {
                repository: repository.name.clone(),
                summary: event.summary.clone(),
                change_request_id: event.change_request_id,
                build_id: event.build_id,
            })
            .await?;
    }

    Ok(())
}

/// Marks one notification read.
pub async fn mark_read(notification: &mut Notification) -> laravel::Result<()> {
    update!(notification {
        read_at: Some(laravel::now())
    })
    .await?;

    Ok(())
}
