use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{ChangeRequest, DiffComment, RepositoryPolicy, User};
use crate::support;

/// The diff: what this change touches, against the base branch, with the notes
/// people left on its lines.
pub async fn show(user: Authenticated<User>, change_request: ChangeRequest) -> laravel::Result<Page> {
    let repository = change_request.repository().first_or_fail().await?;
    user.authorize(RepositoryPolicy::view, &repository).await?;

    if !support::worktree_exists(&change_request).await {
        return Err(support::refused(
            "this change's worktree is gone — recreate it from the files tab, or close the request",
        )
        .into());
    }

    let files = support::worktree_diff(&change_request).await?;

    let comments = DiffComment::query()
        .filter(DiffComment::change_request_id.eq(change_request.id))
        .order_by(DiffComment::id.asc())
        .with(DiffComment::user)
        .get()
        .await?;

    let can_write = user.can(RepositoryPolicy::write, &repository).await?;

    Ok(inertia::render(
        "ChangeRequests/Diff",
        props! {
            change_request,
            repository,
            files,
            comments,
            can_write,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewDiffComment {
    #[validate(required, max_length(500))]
    path: String,
    #[validate(required)]
    line: u64,
    #[validate(required, max_length(2000))]
    body: String,
}

/// Leaves a note on a diff line: the file and the line on the new side it
/// anchors to.
pub async fn store(
    user: Authenticated<User>,
    change_request: ChangeRequest,
    Valid(input): Valid<NewDiffComment>,
) -> laravel::Result<Redirect> {
    let repository = change_request.repository().first_or_fail().await?;

    user.authorize(RepositoryPolicy::write, &repository).await?;
    repository.ensure_writable()?;

    create!(DiffComment {
        change_request: &change_request,
        user: &*user,
        path: input.path.clone(),
        line: input.line,
        body: input.body.clone(),
    })
    .await?;

    Ok(Redirect::to(format!("/change-requests/{}/diff", change_request.id)))
}
