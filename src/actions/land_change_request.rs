use crate::actions::review_evidence;
use crate::models::{ChangeRequest, ChangeRequestState};
use crate::support;
use crate::support::refused;

/// Lands a change request by fast-forwarding its base branch onto the head
/// tip, then removing the worktree. The head branch is kept: the request
/// becomes merged with its merge commit and the branch stays visible for
/// reuse or later deletion.
///
/// The request's latest firing must have passed *at that tip*, and the
/// base branch must not have moved since the branch was cut — the
/// fast-forward is the guarantee that the commit which ships is the commit
/// that passed. This works for any base branch, default or not.
pub async fn land_change_request(pr: &ChangeRequest) -> laravel::Result<String> {
    let Some(tip) = support::head_sha(pr.repository_id, &pr.head_branch).await? else {
        return Err(refused(format!(
            "the branch {} is gone; open a fresh change request",
            pr.head_branch
        ))
        .into());
    };

    let passing = review_evidence::latest_passing_firing(pr.repository_id, &pr.head_branch).await?;

    match passing {
        Some(firing) if firing.sha == tip => {
            // The review evidence at the tip decides: an explicit [review]
            // table or the legacy declared review, plus any unresolved
            // request for changes at this commit. Every blocker is named.
            let blockers = review_evidence::landing_blockers(pr, &tip, &firing).await?;

            if !blockers.is_empty() {
                return Err(refused(blockers.join("; ")).into());
            }
        }
        Some(_) => {
            return Err(refused(format!(
                "the latest firing is stale: push to {} to fire again",
                pr.head_branch
            ))
            .into());
        }
        None => {
            return Err(refused(format!("{} has no passing firing yet", pr.head_branch)).into());
        }
    }

    let base = support::head_sha(pr.repository_id, &pr.base_branch)
        .await?
        .unwrap_or_default();

    if base == tip {
        return Err(refused(format!("the commits are already on {}", pr.base_branch)).into());
    }

    let fast_forwardable = support::is_ancestor(pr.repository_id, &pr.base_branch, &pr.head_branch).await?;

    if !fast_forwardable {
        return Err(refused(format!(
            "the base branch '{}' moved since '{}' was cut: rebase it onto '{}' from the change request",
            pr.base_branch, pr.head_branch, pr.base_branch
        ))
        .into());
    }

    // Compare-and-swap: if another landing moved the base branch first, git
    // refuses and the author sees the moved-base error on retry.
    support::update_branch_ref(pr.repository_id, &pr.base_branch, &tip, &base).await?;

    // The head branch is kept after landing; only the worktree goes.
    support::remove_worktree(pr.repository_id, pr.id).await?;

    Ok(tip)
}

/// Marks the change request merged after a landing.
pub async fn mark_landed(pr: &mut ChangeRequest, sha: String) -> laravel::Result<()> {
    use laravel::model::update;

    update!(pr {
        state: ChangeRequestState::Merged,
        merge_commit_sha: sha,
        merged_at: laravel::now(),
    })
    .await?;

    Ok(())
}
