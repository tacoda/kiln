use laravel::prelude::*;

use crate::actions::{land_change_request, mark_landed};
use crate::http::handlers::change_requests;
use crate::models::{ChangeRequest, ChangeRequestState, RepositoryPolicy, User};

/// Lands an open change request whose latest firing passed. A fast-forward
/// reuses the passing firing, so no new one is needed.
pub async fn store(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;

    laravel::abort_unless(change_request.state == ChangeRequestState::Open, 409)?;

    let sha = land_change_request(&change_request).await?;

    let mut change_request = change_request;

    mark_landed(&mut change_request, sha.clone()).await?;

    crate::actions::record_journey(
        &repository,
        "change_request.landed",
        &format!(
            "change request #{} landed on {} as {}",
            change_request.number,
            change_request.base_branch,
            &sha[..7.min(sha.len())]
        ),
        Some(&change_request),
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(change_requests::show, &change_request))
}
