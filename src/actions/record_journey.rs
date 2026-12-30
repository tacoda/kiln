use laravel::mail;
use laravel::model::{create, update};

use crate::actions::notify;
use crate::mail::NotificationMail;
use crate::models::{AgentRun, Build, ChangeRequest, Issue, JourneyEvent, Notification, Repository, User};
use crate::support::{NotificationCategory, Redactor};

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
/// notifications to everyone party to the event — the actor excepted.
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
    // The summary is masked centrally as defense in depth (K5): a history or
    // notification entry never carries a secret value, even when a caller
    // interpolated one into its text.
    let redactor = Redactor::for_repository(repository).await?;
    let summary = redactor.mask(summary);

    let event = create!(JourneyEvent {
        repository,
        change_request_id: targets.change_request.map(|cr| cr.id),
        build_id: targets.build.map(|b| b.id),
        agent_run_id: targets.agent_run.map(|r| r.id),
        issue_id: targets.issue.map(|i| i.id),
        user_id: actor.map(|u| u.id),
        kind: kind.to_owned(),
        summary: summary.clone(),
    })
    .await?;

    notify::dispatch(repository, &event).await?;

    Ok(event)
}

/// A review request goes to the named reviewers only: one journey entry on
/// the change, then a notification and a queued email for each reviewer —
/// never to the other parties of the repository. The actor is skipped when
/// they are among the named reviewers, and a reviewer who turned the
/// comments & reviews category off gets neither.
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

    let url = format!("{}{}", laravel::config::config().app.url, event.link());

    for reviewer in reviewers {
        if reviewer.id == actor.id || !reviewer.allows_notification(NotificationCategory::CommentsReviews) {
            continue;
        }

        create!(Notification {
            user: reviewer,
            journey_event: &event,
        })
        .await?;

        // The mail is queued, not sent inline: a mail problem must not fail
        // the action that requested the review.
        if let Err(error) = mail::to(&reviewer.email)
            .queue(NotificationMail {
                repository: repository.name.clone(),
                summary: event.summary.clone(),
                url: Some(url.clone()),
            })
            .await
        {
            tracing::warn!(reviewer_id = reviewer.id, event_id = event.id, %error, "couldn't queue the review request mail");
        }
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
