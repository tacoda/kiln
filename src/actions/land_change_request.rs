use crate::models::{Build, BuildStatus, ChangeRequest, ChangeRequestState};
use crate::support;
use crate::support::refused;

/// Lands a change request by fast-forwarding the trunk onto its branch tip.
///
/// The request's latest firing must have passed *at that tip*, and the trunk
/// must not have moved since the branch was cut — the fast-forward is the
/// guarantee that the commit which ships is the commit that passed.
pub async fn land_change_request(pr: &ChangeRequest) -> laravel::Result<String> {
    let Some(tip) = support::head_sha(pr.repository_id, &pr.head_branch).await? else {
        return Err(refused(format!(
            "the branch {} is gone; open a fresh change request",
            pr.head_branch
        ))
        .into());
    };

    let passing = Build::query()
        .filter(
            Build::repository_id.eq(pr.repository_id)
                & Build::branch.eq(&pr.head_branch)
                & Build::status.eq(BuildStatus::Succeeded),
        )
        .order_by(Build::id.desc())
        .first()
        .await?;

    match passing {
        Some(firing) if firing.sha == tip => {
            // Evidence before the decision: when the branch's workflow
            // declares an agent review, the trunk accepts the change only
            // after that review reported on the passing firing.
            if crate::workflows::declared_review::declared(pr.repository_id, &pr.head_branch).await? {
                // The review is done when an agent reported on the passing
                // firing, or when a person read the case file and approved.
                let reviewed = crate::models::AgentRun::query()
                    .filter(
                        crate::models::AgentRun::build_id.eq(firing.id)
                            & crate::models::AgentRun::status.eq(crate::models::AgentStatus::Succeeded),
                    )
                    .first()
                    .await?
                    .is_some();

                let approvals = crate::models::ChangeRequestApproval::query()
                    .filter(crate::models::ChangeRequestApproval::change_request_id.eq(pr.id))
                    .get()
                    .await?;

                let approved = approvals
                    .iter()
                    .any(|approval| approval.sha.as_deref() == Some(tip.as_str()) && approval.user_id != pr.user_id);

                if !reviewed && !approved {
                    let message = if approvals.is_empty() {
                        format!(
                            "the declared review hasn't reported on firing #{} yet, and no person has approved",
                            firing.id
                        )
                    } else {
                        format!(
                            "the approval is for an older commit — approve {} to satisfy the declared review",
                            &tip[..7.min(tip.len())]
                        )
                    };

                    return Err(refused(message).into());
                }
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

    let trunk = support::head_sha(pr.repository_id, &pr.base_branch)
        .await?
        .unwrap_or_default();

    if trunk == tip {
        return Err(refused(format!("the commits are already on {}", pr.base_branch)).into());
    }

    let fast_forwardable = support::is_ancestor(pr.repository_id, &pr.base_branch, &pr.head_branch).await?;

    if !fast_forwardable {
        return Err(refused(format!(
            "the trunk moved since {} was cut: rebase it onto the trunk from the change request",
            pr.head_branch
        ))
        .into());
    }

    // Compare-and-swap: if another landing moved the trunk first, git
    // refuses and the author sees the moved-trunk error on retry.
    support::update_branch_ref(pr.repository_id, &pr.base_branch, &tip, &trunk).await?;

    support::delete_branch(pr.repository_id, &pr.head_branch).await?;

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
