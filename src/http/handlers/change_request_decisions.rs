use laravel::model::create;
use laravel::prelude::*;

use crate::actions::review_evidence;
use crate::models::{ChangeRequest, ChangeRequestApproval, ChangeRequestState, RepositoryPolicy, ReviewDecision, User};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewDecision {
    /// The decision recorded at the tip; S3 records requests for changes,
    /// while approvals stay on /approvals.
    #[validate(required, one_of("changes_requested"))]
    decision: String,
    /// Why the reviewer asks for changes.
    #[validate(required, max_length(4000))]
    note: String,
}

/// A reviewer requests changes at the current tip: the decision is recorded
/// with the commit and the note, and it blocks landing at that tip until the
/// reviewer approves the same commit or a new tip arrives. The author cannot
/// request changes on their own change, and read roles cannot decide.
pub async fn store(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<NewDecision>,
) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    if user.id == change_request.user_id {
        return Err(support::refused(
            "the author cannot request changes on their own change — ask another write member to read it",
        )
        .into());
    }

    let Some(tip) = support::head_sha(repository.id, &change_request.head_branch).await? else {
        return Err(support::refused("the change branch is gone; close this change request").into());
    };

    // Reviewers decide on the passing tip, like the landing reads them.
    let passing = review_evidence::latest_passing_firing(repository.id, &change_request.head_branch).await?;

    if passing.as_ref().is_none_or(|firing| firing.sha != tip) {
        return Err(support::refused("wait for the checks to pass at the current tip before deciding").into());
    }

    // The validator's one_of leaves only this decision.
    let decision = match input.decision.as_str() {
        "changes_requested" => ReviewDecision::ChangesRequested,
        other => return Err(support::refused(format!("unknown review decision '{other}'")).into()),
    };

    let note = input.note.trim();

    if note.is_empty() {
        return Err(support::refused("a request for changes needs a note — say what must change").into());
    }

    // One decision per reviewer per commit: re-deciding at the same tip
    // replaces the previous decision at that commit.
    if let Some(existing) = ChangeRequestApproval::query()
        .filter(
            ChangeRequestApproval::change_request_id.eq(change_request.id)
                & ChangeRequestApproval::user_id.eq(user.id)
                & ChangeRequestApproval::sha.eq(&tip),
        )
        .first()
        .await?
    {
        existing.delete().await?;
    }

    create!(ChangeRequestApproval {
        change_request: &change_request,
        person: &*user,
        sha: Some(tip.clone()),
        decision,
        note: Some(note.to_owned()),
    })
    .await?;

    crate::actions::record_journey(
        &repository,
        "change_request.changes_requested",
        &format!(
            "{} requested changes on change request #{} at {}: {note}",
            user.name,
            change_request.number,
            &tip[..7.min(tip.len())]
        ),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
