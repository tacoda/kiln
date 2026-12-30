use laravel::db::Json;
use laravel::mail;
use laravel::model::create;

use crate::mail::NotificationMail;
use crate::models::{
    AgentRun, Build, ChangeRequest, ChangeRequestApproval, ChangeRequestReviewRequest, DeployApproval, DiffComment,
    Issue, IssueComment, JourneyEvent, Membership, Notification, Repository, Role, User,
};
use crate::support::{NotificationCategory, NotificationPreferences};

/// The one place that maps a journey event to the people party to it. The
/// actor is always excluded by the caller; an unrelated member must never
/// appear here.
pub async fn recipients(repository: &Repository, event: &JourneyEvent) -> laravel::Result<Vec<User>> {
    let mut ids = recipient_ids(repository, event).await?;

    // The actor never gets a notification about their own action.
    if let Some(actor_id) = event.user_id {
        ids.retain(|id| *id != actor_id);
    }

    ids.sort_unstable();
    ids.dedup();

    let mut users = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(user) = User::find(id).await? {
            users.push(user);
        }
    }

    Ok(users)
}

/// The participant ids for an event, by what the event concerns. The order
/// of the checks is the mapping: a change request first (its participants
/// cover comments, reviews, approvals and agent dispatches), then an issue,
/// then a run, then an agent session, then repository-level admin events.
async fn recipient_ids(repository: &Repository, event: &JourneyEvent) -> laravel::Result<Vec<u64>> {
    let kind = event.kind.as_str();

    if let Some(change_request_id) = event.change_request_id {
        return change_request_participants(change_request_id).await;
    }

    if let Some(issue_id) = event.issue_id {
        return issue_participants(issue_id).await;
    }

    if let Some(build_id) = event.build_id {
        if kind.starts_with("deploy.") {
            return deploy_gate_deciders(repository, build_id).await;
        }

        return run_participants(repository, build_id, event).await;
    }

    if let Some(agent_run_id) = event.agent_run_id {
        return agent_session_participants(agent_run_id).await;
    }

    // Repository-level events (settings, members, mirrors, branches, ...)
    // and anything without a target: the owner and the admins, never every
    // reader.
    admin_participants(repository).await
}

/// Everyone party to a change request: its author, its commenters (on the
/// request and on the diff), its requested reviewers, its approvers, and
/// the dispatcher of any agent run attached to it.
async fn change_request_participants(change_request_id: u64) -> laravel::Result<Vec<u64>> {
    let change_request = ChangeRequest::find_or_fail(change_request_id).await?;

    let mut ids = vec![change_request.user_id];

    ids.extend(
        IssueComment::query()
            .filter(IssueComment::change_request_id.eq(change_request_id))
            .pluck(IssueComment::user_id)
            .await?,
    );

    ids.extend(
        DiffComment::query()
            .filter(DiffComment::change_request_id.eq(change_request_id) & DiffComment::user_id.is_not_null())
            .pluck(DiffComment::user_id)
            .await?
            .into_iter()
            .flatten(),
    );

    ids.extend(
        ChangeRequestReviewRequest::query()
            .filter(ChangeRequestReviewRequest::change_request_id.eq(change_request_id))
            .pluck(ChangeRequestReviewRequest::reviewer_id)
            .await?,
    );

    ids.extend(
        ChangeRequestApproval::query()
            .filter(ChangeRequestApproval::change_request_id.eq(change_request_id))
            .pluck(ChangeRequestApproval::user_id)
            .await?,
    );

    ids.extend(
        AgentRun::query()
            .filter(AgentRun::change_request_id.eq(change_request_id))
            .pluck(AgentRun::user_id)
            .await?,
    );

    Ok(ids)
}

/// The issue's author plus everyone who commented on it.
async fn issue_participants(issue_id: u64) -> laravel::Result<Vec<u64>> {
    let issue = Issue::find_or_fail(issue_id).await?;

    let mut ids = vec![issue.user_id];

    ids.extend(
        IssueComment::query()
            .filter(IssueComment::issue_id.eq(issue_id))
            .pluck(IssueComment::user_id)
            .await?,
    );

    Ok(ids)
}

/// Who cares about a run: on a change request's branch, the request's
/// participants; a manual run (or a re-run of one) reaches its triggerer plus
/// the owner; any other run off a change branch — pushes and schedules on the
/// default branch — reaches the owner and the admins.
async fn run_participants(repository: &Repository, build_id: u64, event: &JourneyEvent) -> laravel::Result<Vec<u64>> {
    let build = Build::find_or_fail(build_id).await?;

    let on_change_request = ChangeRequest::query()
        .filter(
            ChangeRequest::repository_id.eq(repository.id) & ChangeRequest::head_branch.eq(&build.branch),
        )
        .first()
        .await?;

    if let Some(change_request) = on_change_request {
        return change_request_participants(change_request.id).await;
    }

    if build.trigger == "manual" {
        let mut ids = vec![repository.user_id];
        if let Some(actor_id) = event.user_id {
            ids.push(actor_id);
        }

        return Ok(ids);
    }

    admin_participants(repository).await
}

/// A waiting deploy or person gate reaches the members whose role can decide
/// it — the gate's required role when it names one, otherwise write and
/// admin — plus the owner.
async fn deploy_gate_deciders(repository: &Repository, build_id: u64) -> laravel::Result<Vec<u64>> {
    let roles: Vec<Option<String>> = DeployApproval::query()
        .filter(DeployApproval::build_id.eq(build_id))
        .pluck(DeployApproval::role)
        .await?;

    let mut required: Vec<Role> = vec![Role::Write, Role::Admin];
    if roles.iter().flatten().any(|role| role == "admin") {
        required.retain(|role| *role == Role::Admin);
    }

    let mut ids = vec![repository.user_id];

    let memberships = Membership::query()
        .filter(Membership::repository_id.eq(repository.id) & Membership::role.is_in(required))
        .get()
        .await?;

    ids.extend(memberships.into_iter().map(|membership| membership.user_id));

    Ok(ids)
}

/// An agent session reaches its dispatcher, plus the change request's
/// participants when the session is attached to one.
async fn agent_session_participants(agent_run_id: u64) -> laravel::Result<Vec<u64>> {
    let agent_run = AgentRun::find_or_fail(agent_run_id).await?;

    let mut ids = vec![agent_run.user_id];

    if let Some(change_request_id) = agent_run.change_request_id {
        ids.extend(change_request_participants(change_request_id).await?);
    }

    Ok(ids)
}

/// The repository owner plus the members holding the admin role.
async fn admin_participants(repository: &Repository) -> laravel::Result<Vec<u64>> {
    let mut ids = vec![repository.user_id];

    let memberships = Membership::query()
        .filter(Membership::repository_id.eq(repository.id) & Membership::role.eq(Role::Admin))
        .get()
        .await?;

    ids.extend(memberships.into_iter().map(|membership| membership.user_id));

    Ok(ids)
}

/// Writes one notification per resolved recipient and queues its mail. The
/// actor is excluded, a recipient whose preference for the event's category
/// is off gets neither, and a queueing failure is logged, never propagated:
/// a mail problem must not fail the action that recorded the event.
pub async fn dispatch(repository: &Repository, event: &JourneyEvent) -> laravel::Result<()> {
    let category = NotificationCategory::of_kind(&event.kind);
    let url = absolute_url(event);

    for user in recipients(repository, event).await? {
        if !user.allows_notification(category) {
            continue;
        }

        create!(Notification {
            user: &user,
            journey_event: event,
        })
        .await?;

        if let Err(error) = mail::to(&user.email)
            .queue(NotificationMail {
                repository: repository.name.clone(),
                summary: event.summary.clone(),
                url: Some(url.clone()),
            })
            .await
        {
            tracing::warn!(user_id = user.id, event_id = event.id, %error, "couldn't queue the notification mail");
        }
    }

    Ok(())
}

/// The absolute target URL the mail links to.
fn absolute_url(event: &JourneyEvent) -> String {
    format!("{}{}", laravel::config::config().app.url, event.link())
}

/// The preferences a user holds, for the Settings page: the stored document
/// or the defaults when none is stored yet.
pub fn preferences_of(user: &User) -> NotificationPreferences {
    user.notification_preferences
        .as_ref()
        .map(|json: &Json<NotificationPreferences>| json.0.clone())
        .unwrap_or_default()
}
