use laravel::mail;
use laravel::model::{create, update};

use crate::mail::NotificationMail;
use crate::models::{AgentRun, Build, ChangeRequest, Issue, JourneyEvent, Notification, Repository, User};

/// The work an event concerns: any of the change, run, agent session, or
/// issue it links to.
#[derive(Default)]
pub struct EventTargets<'a> {
    pub change_request: Option<&'a ChangeRequest>,
    pub build: Option<&'a Build>,
    pub agent_run: Option<&'a AgentRun>,
    pub issue: Option<&'a Issue>,
}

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
    let targets = EventTargets {
        change_request,
        build,
        agent_run,
        ..Default::default()
    };

    record_event(repository, kind, summary, targets, actor).await
}

/// The same entry, with any target the action concerns, an issue included.
pub async fn record_event(
    repository: &Repository,
    kind: &str,
    summary: &str,
    targets: EventTargets<'_>,
    actor: Option<&User>,
) -> laravel::Result<JourneyEvent> {
    let event = create!(JourneyEvent {
        repository,
        change_request_id: targets.change_request.map(|cr| cr.id),
        build_id: targets.build.map(|b| b.id),
        agent_run_id: targets.agent_run.map(|r| r.id),
        issue_id: targets.issue.map(|i| i.id),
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

/// A review request goes to the named reviewers only: one journey entry on
/// the change, then a notification and an email for each reviewer — never to
/// the other parties of the repository. The actor is skipped when they are
/// among the named reviewers.
pub async fn record_review_request(
    repository: &Repository,
    change_request: &ChangeRequest,
    summary: &str,
    actor: &User,
    reviewers: &[User],
) -> laravel::Result<JourneyEvent> {
    let event = create!(JourneyEvent {
        repository,
        change_request_id: Some(change_request.id),
        user_id: Some(actor.id),
        kind: "change_request.review_requested".to_owned(),
        summary: summary.to_owned(),
    })
    .await?;

    for reviewer in reviewers {
        if reviewer.id == actor.id {
            continue;
        }

        create!(Notification {
            user: reviewer,
            journey_event: &event,
        })
        .await?;

        // The same record emails the reviewer; the mailer's driver decides
        // whether that means the postbox or the log.
        mail::to(&reviewer.email)
            .send(NotificationMail {
                repository: repository.name.clone(),
                summary: event.summary.clone(),
                change_request_id: event.change_request_id,
                build_id: event.build_id,
            })
            .await?;
    }

    Ok(event)
}

/// Marks one notification read.
pub async fn mark_read(notification: &mut Notification) -> laravel::Result<()> {
    update!(notification {
        read_at: Some(laravel::now())
    })
    .await?;

    Ok(())
}
