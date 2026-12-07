use laravel::model::create;
use laravel::prelude::*;

use crate::models::{ChangeRequest, ChangeRequestApproval, ChangeRequestState, RepositoryPolicy, User};

/// A person approves the change: evidence they read the case file, and one
/// of the two ways a declared review is satisfied.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    if change_request.state != ChangeRequestState::Open {
        return Err(crate::support::refused("this change request has already been decided").into());
    }

    let already = ChangeRequestApproval::query()
        .filter(ChangeRequestApproval::change_request_id.eq(change_request.id))
        .count()
        .await?;

    if already > 0 {
        return Err(crate::support::refused("this change request is already approved").into());
    }

    create!(ChangeRequestApproval {
        change_request: &change_request,
        person: &*user,
    })
    .await?;

    crate::actions::record_journey(
        &repository,
        "change_request.approved",
        &format!("{} approved change request #{}", user.name, change_request.number),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::change_requests::show, &change_request))
}
