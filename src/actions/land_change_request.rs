use crate::models::{Build, BuildStatus, ChangeRequest, ChangeRequestState};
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
            let review_policy = crate::workflows::declared_review::policy(pr.repository_id, &pr.head_branch).await?;

            match review_policy.explicit {
                // An explicit [review] table is authoritative: the landing
                // needs its approvals at the tip, and its agent policy decides
                // whether a succeeded agent report on the passing firing
                // fills one approval slot.
                Some((required, agent)) => {
                    let approvals = crate::models::ChangeRequestApproval::query()
                        .filter(crate::models::ChangeRequestApproval::change_request_id.eq(pr.id))
                        .get()
                        .await?;

                    let mut approvers: Vec<u64> = approvals
                        .iter()
                        .filter(|approval| {
                            approval.sha.as_deref() == Some(tip.as_str()) && approval.user_id != pr.user_id
                        })
                        .map(|approval| approval.user_id)
                        .collect();

                    approvers.sort_unstable();
                    approvers.dedup();

                    let count = approvers.len() as u64;

                    let agent_filled = agent
                        && crate::models::AgentRun::query()
                            .filter(
                                crate::models::AgentRun::build_id.eq(firing.id)
                                    & crate::models::AgentRun::status.eq(crate::models::AgentStatus::Succeeded),
                            )
                            .first()
                            .await?
                            .is_some();

                    let required_humans = required.saturating_sub(agent_filled as u64);

                    let mut blockers = Vec::new();

                    if count < required_humans {
                        blockers.push(format!(
                            "approvals {count} of {required} at {} — {required_humans} distinct non-author write members must approve the current commit",
                            &tip[..7.min(tip.len())]
                        ));
                    }

                    if agent && !agent_filled {
                        blockers.push(format!("the agent review hasn't reported on firing #{}", firing.id));
                    }

                    if !blockers.is_empty() {
                        return Err(refused(blockers.join("; ")).into());
                    }
                }
                // Legacy fallback: when no file declares [review], a kiln/agent
                // step anywhere implies the declared review, satisfied by an
                // agent report on the passing firing or one human approval at
                // the tip.
                None if review_policy.legacy_declared => {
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

                    let approved = approvals.iter().any(|approval| {
                        approval.sha.as_deref() == Some(tip.as_str()) && approval.user_id != pr.user_id
                    });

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
                None => {}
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
