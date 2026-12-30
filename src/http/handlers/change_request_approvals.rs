use laravel::model::create;
use laravel::prelude::*;

use crate::actions::review_evidence;
use crate::models::{ChangeRequest, ChangeRequestApproval, ChangeRequestState, RepositoryPolicy, ReviewDecision, User};
use crate::support;

/// A person approves the change at its current tip: evidence they read the
/// case file, and one of the two ways a declared review is satisfied. The
/// approval names the commit, so a later commit makes it stale and the
/// reviewer can approve again at the new tip; the author cannot approve their
/// own change.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    if user.id == change_request.user_id {
        return Err(support::refused(
            "the author cannot approve their own change — ask another write member to read it",
        )
        .into());
    }

    let Some(tip) = support::head_sha(repository.id, &change_request.head_branch).await? else {
        return Err(support::refused("the change branch is gone; close this change request").into());
    };

    let passing = review_evidence::latest_passing_firing(repository.id, &change_request.head_branch).await?;

    if passing.as_ref().is_none_or(|firing| firing.sha != tip) {
        return Err(support::refused("wait for the checks to pass at the current tip before approving").into());
    }

    // One decision per reviewer per commit: approving again at the same tip
    // is refused, while an older approval (or an older request for changes)
    // stays on the record as history and this approval names the new tip.
    let existing = ChangeRequestApproval::query()
        .filter(
            ChangeRequestApproval::change_request_id.eq(change_request.id)
                & ChangeRequestApproval::user_id.eq(user.id)
                & ChangeRequestApproval::sha.eq(&tip),
        )
        .first()
        .await?;

    match existing {
        Some(existing) if existing.decision == ReviewDecision::Approved => {
            return Err(support::refused("you already approved this change request at this commit").into());
        }
        // The reviewer requested changes at this tip before and now approves
        // the same commit: the approval replaces that decision.
        Some(existing) => {
            existing.delete().await?;
        }
        None => {}
    }

    create!(ChangeRequestApproval {
        change_request: &change_request,
        person: &*user,
        sha: Some(tip.clone()),
        decision: ReviewDecision::Approved,
        note: None,
    })
    .await?;

    crate::actions::record_journey(
        &repository,
        "change_request.approved",
        &format!(
            "{} approved change request #{} at {}",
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
