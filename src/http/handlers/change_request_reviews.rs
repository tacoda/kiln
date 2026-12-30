use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{
    ChangeRequest, ChangeRequestReviewRequest, ChangeRequestState, Membership, RepositoryPolicy, Role, User,
};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewReviewRequest {
    /// The named reviewers, one per `reviewer_ids[]` form field.
    #[validate(each(min_value(1)))]
    reviewer_ids: Option<Vec<u64>>,
}

/// Sends the change request to named reviewers: every reviewer must be a
/// write-capable member and never the author. Each request is recorded at the
/// current tip and only the named reviewers are notified, with a link to the
/// change. Re-requesting a reviewer after new commits refreshes the request
/// to the new tip.
pub async fn store(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<NewReviewRequest>,
) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    let Some(tip) = support::head_sha(repository.id, &change_request.head_branch).await? else {
        return Err(support::refused("the change branch is gone; close this change request").into());
    };

    // Dedup, keeping the order the form sent.
    let mut reviewer_ids: Vec<u64> = Vec::new();
    for id in input.reviewer_ids.unwrap_or_default() {
        if !reviewer_ids.contains(&id) {
            reviewer_ids.push(id);
        }
    }

    if reviewer_ids.is_empty() {
        return Err(support::refused("name at least one reviewer — pick a write member who is not the author").into());
    }

    // Every named reviewer is checked before anything is recorded.
    let mut reviewers: Vec<User> = Vec::new();

    for id in &reviewer_ids {
        let Some(reviewer) = User::find(*id).await? else {
            return Err(support::refused(format!(
                "no account #{id} exists — ask them to register on this kiln first"
            ))
            .into());
        };

        if reviewer.id == change_request.user_id {
            return Err(
                support::refused("the author cannot review their own change — pick another write member").into(),
            );
        }

        let write_capable = repository.user_id == reviewer.id
            || Membership::query()
                .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(reviewer.id))
                .first()
                .await?
                .is_some_and(|membership| matches!(membership.role, Role::Admin | Role::Write));

        if !write_capable {
            return Err(support::refused(format!(
                "{} is not a write member of this repository — reviewers need write access",
                reviewer.name
            ))
            .into());
        }

        reviewers.push(reviewer);
    }

    // One row per reviewer at the current tip; re-request refreshes in place.
    for reviewer in &reviewers {
        match ChangeRequestReviewRequest::query()
            .filter(
                ChangeRequestReviewRequest::change_request_id.eq(change_request.id)
                    & ChangeRequestReviewRequest::reviewer_id.eq(reviewer.id),
            )
            .first()
            .await?
        {
            Some(mut request) => {
                update!(request {
                    requested_by_id: user.id,
                    sha: Some(tip.clone()),
                })
                .await?;
            }
            None => {
                create!(ChangeRequestReviewRequest {
                    change_request: &change_request,
                    reviewer,
                    requested_by: &*user,
                    sha: Some(tip.clone()),
                })
                .await?;
            }
        }
    }

    let summary = format!(
        "{} requested your review of change request #{} — /change-requests/{}",
        user.name, change_request.number, change_request.id
    );

    crate::actions::record_review_request(&repository, &change_request, &summary, &user, &reviewers).await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}

/// Withdraws one review request: only the person who sent it or the named
/// reviewer can cancel it.
pub async fn destroy(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    review_request: ChangeRequestReviewRequest,
) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    if change_request.state != ChangeRequestState::Open {
        return Err(support::refused("this change request has already been decided").into());
    }

    if review_request.change_request_id != change_request.id {
        laravel::abort!(404);
    }

    if user.id != review_request.requested_by_id && user.id != review_request.reviewer_id {
        return Err(
            support::refused("only the person who requested the review or the named reviewer can withdraw it").into(),
        );
    }

    let reviewer_name = review_request
        .reviewer()
        .first()
        .await?
        .map(|reviewer| reviewer.name)
        .unwrap_or_else(|| "a reviewer".to_owned());

    review_request.delete().await?;

    crate::actions::record_journey(
        &repository,
        "change_request.review_withdrawn",
        &format!(
            "{} withdrew the review request for {} on change request #{}",
            user.name, reviewer_name, change_request.number
        ),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
