use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::{
    AgentRun, AgentStatus, Build, BuildStatus, ChangeRequest, Issue, IssueComment, JourneyEvent, Repository,
    RepositoryPolicy, User,
};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewChangeRequest {
    #[validate(required, max_length(255))]
    title: String,
    body: Option<String>,
    /// The base branch to land into; empty means the repository's default branch.
    #[validate(max_length(255))]
    base_branch: Option<String>,
    /// An existing branch to use as the head; empty means a new `change/{number}`
    /// branch cut from the base.
    #[validate(max_length(255))]
    head_branch: Option<String>,
}

pub async fn index(user: Authenticated<User>, repository: Repository) -> laravel::Result<Page> {
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let change_requests = repository
        .change_requests()
        .order_by(ChangeRequest::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "ChangeRequests/Index",
        props! {
            repository,
            change_requests,
            is_sample => Repository::is_sample(&repository.name),
            sample_action => crate::http::handlers::sample_repository::action_prop(),
        },
    ))
}

pub async fn show(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Page> {
    authorize(&user, &change_request).await?;

    let repository = change_request.repository().first_or_fail().await?;

    let author = change_request.author().first_or_fail().await?;

    let default_branch = support::default_branch(repository.id).await?;

    // CI is either the legacy build commands or workflow files on the default branch.
    let has_ci = !repository.commands.0.is_empty()
        || !crate::support::workflow_files(repository.id, &default_branch)
            .await?
            .is_empty();

    // The checks for this request: the firings of its change branch, newest
    // first, with their steps.
    let checks = Build::query()
        .filter(Build::repository_id.eq(repository.id) & Build::branch.eq(&change_request.head_branch))
        .order_by(Build::id.desc())
        .limit(10)
        .with(Build::steps)
        .get()
        .await?;

    // The whole thing on one page: the issue the request came from, and the
    // one discussion — the issue's comments and the request's own — together.
    let issue = match change_request.issue_id {
        Some(issue_id) => Some(Issue::query().with(Issue::author).find_or_fail(issue_id).await?),
        None => None,
    };

    let mut discussion_filter = IssueComment::change_request_id.eq(change_request.id);

    if let Some(issue_id) = change_request.issue_id {
        discussion_filter |= IssueComment::issue_id.eq(issue_id);
    }

    let discussion = IssueComment::query()
        .filter(discussion_filter)
        .order_by(IssueComment::created_at.asc())
        .with(IssueComment::author)
        .get()
        .await?;

    // The agent runs working this request — the handoff history between the
    // user and agents.
    let agent_runs = AgentRun::query()
        .filter(AgentRun::change_request_id.eq(change_request.id))
        .order_by(AgentRun::id.desc())
        .with(AgentRun::user)
        .get()
        .await?;

    // The notes people left on the diff lines: the case file carries them
    // with the rest of the discussion.
    let diff_comments = crate::models::DiffComment::query()
        .filter(crate::models::DiffComment::change_request_id.eq(change_request.id))
        .order_by(crate::models::DiffComment::id.asc())
        .with(crate::models::DiffComment::user)
        .get()
        .await?;

    // The journey log ties the request's parts together.
    let journey = JourneyEvent::query()
        .filter(JourneyEvent::change_request_id.eq(change_request.id))
        .order_by(JourneyEvent::id.asc())
        .with(JourneyEvent::actor)
        .get()
        .await?;

    // The people who approved the change: evidence on the case file.
    let approvals = crate::models::ChangeRequestApproval::query()
        .filter(crate::models::ChangeRequestApproval::change_request_id.eq(change_request.id))
        .with(crate::models::ChangeRequestApproval::person)
        .get()
        .await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    // The commits this change carries, from the base branch to the head
    // branch, with their authors — empty when either branch is gone.
    let commits =
        support::branch_commits(repository.id, &change_request.base_branch, &change_request.head_branch).await?;

    // The evidence the land decision reads: the review policy the branch's
    // workflow declares — an explicit [review] table or a kiln/agent step —
    // and whether an agent reported on the latest firing.
    let review_policy = crate::workflows::declared_review::policy(repository.id, &change_request.head_branch).await?;

    let review_required = review_policy.legacy_declared || review_policy.explicit.is_some();

    let passing = checks.first().filter(|firing| firing.status == BuildStatus::Succeeded);

    let review_reported = match passing {
        Some(firing) => AgentRun::query()
            .filter(AgentRun::build_id.eq(firing.id) & AgentRun::status.eq(AgentStatus::Succeeded))
            .first()
            .await?
            .is_some(),
        None => false,
    };

    let current_tip = passing.map(|firing| firing.sha.clone());

    let approval_current = current_tip.as_deref().is_some_and(|tip| {
        approvals
            .iter()
            .any(|approval| approval.sha.as_deref() == Some(tip) && approval.user_id != change_request.user_id)
    });

    let can_approve = can_write
        && user.id != change_request.user_id
        && current_tip.as_deref().is_some_and(|tip| {
            !approvals
                .iter()
                .any(|approval| approval.user_id == user.id && approval.sha.as_deref() == Some(tip))
        });

    Ok(inertia::render(
        "ChangeRequests/Show",
        props! {
            change_request,
            repository,
            author,
            issue,
            discussion,
            diff_comments,
            agent_runs,
            journey,
            checks,
            commits,
            has_ci,
            approvals,
            can_write,
            can_approve,
            approval_current,
            review_required,
            review_reported,
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewChangeRequest>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    let base_branch = input.base_branch.as_deref().map(str::trim).filter(|b| !b.is_empty());
    let head_branch = input.head_branch.as_deref().map(str::trim).filter(|b| !b.is_empty());

    let change_request = actions::open_change_request_with_branches(
        &repository,
        &user,
        &input.title,
        &input.body,
        None,
        base_branch,
        head_branch,
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}

async fn authorize(user: &Authenticated<User>, change_request: &ChangeRequest) -> laravel::Result<()> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::view, &repository).await
}
