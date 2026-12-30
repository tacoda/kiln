use crate::models::{AgentRun, AgentStatus, Build, BuildStatus, ChangeRequest, ChangeRequestApproval, ReviewDecision};

/// The newest succeeded firing on a branch, if any — the firing a landing or
/// a decision is decided on.
pub async fn latest_passing_firing(repository_id: u64, branch: &str) -> laravel::Result<Option<Build>> {
    Build::query()
        .filter(
            Build::repository_id.eq(repository_id)
                & Build::branch.eq(branch)
                & Build::status.eq(BuildStatus::Succeeded),
        )
        .order_by(Build::id.desc())
        .first()
        .await
}

/// The review evidence at one tip, read by the landing and by the case file:
/// every reason the change cannot land at `tip` even though `firing` passed
/// there. An explicit [review] table is authoritative; without one the
/// legacy kiln/agent declared review applies; and an unresolved request for
/// changes at the tip always blocks.
pub async fn landing_blockers(pr: &ChangeRequest, tip: &str, firing: &Build) -> laravel::Result<Vec<String>> {
    let decisions = ChangeRequestApproval::query()
        .filter(ChangeRequestApproval::change_request_id.eq(pr.id))
        .get()
        .await?;

    let mut blockers = Vec::new();

    // A request for changes at the tip blocks the landing until its reviewer
    // approves the same commit or a new tip arrives.
    for decision in &decisions {
        if decision.decision != ReviewDecision::ChangesRequested || decision.sha.as_deref() != Some(tip) {
            continue;
        }

        let name = decision
            .person()
            .first()
            .await?
            .map(|person| person.name)
            .unwrap_or_else(|| "a reviewer".to_owned());

        let note: String = decision.note.clone().unwrap_or_default().chars().take(80).collect();

        blockers.push(format!(
            "{} requested changes at {}: \"{}\" — they must approve the current commit or push a new one",
            name,
            &tip[..7.min(tip.len())],
            note
        ));
    }

    let review_policy = crate::workflows::declared_review::policy(pr.repository_id, &pr.head_branch).await?;

    match review_policy.explicit {
        // An explicit [review] table is authoritative: the landing needs its
        // approvals at the tip, and its agent policy decides whether a
        // succeeded agent report on the passing firing fills one slot.
        Some((required, agent)) => {
            let mut approvers: Vec<u64> = decisions
                .iter()
                .filter(|decision| {
                    decision.decision == ReviewDecision::Approved
                        && decision.sha.as_deref() == Some(tip)
                        && decision.user_id != pr.user_id
                })
                .map(|decision| decision.user_id)
                .collect();

            approvers.sort_unstable();
            approvers.dedup();

            let count = approvers.len() as u64;

            let agent_filled = agent && agent_reported(firing).await?;

            let required_humans = required.saturating_sub(agent_filled as u64);

            if count < required_humans {
                blockers.push(format!(
                    "approvals {count} of {required} at {} — {required_humans} distinct non-author write members must approve the current commit",
                    &tip[..7.min(tip.len())]
                ));
            }

            if agent && !agent_filled {
                blockers.push(format!("the agent review hasn't reported on firing #{}", firing.id));
            }
        }
        // Legacy fallback: when no file declares [review], a kiln/agent step
        // anywhere implies the declared review, satisfied by an agent report
        // on the passing firing or one human approval at the tip.
        None if review_policy.legacy_declared => {
            let reviewed = agent_reported(firing).await?;

            let approved = decisions.iter().any(|decision| {
                decision.decision == ReviewDecision::Approved
                    && decision.sha.as_deref() == Some(tip)
                    && decision.user_id != pr.user_id
            });

            if !reviewed && !approved {
                let message = if decisions.is_empty() {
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

                blockers.push(message);
            }
        }
        None => {}
    }

    Ok(blockers)
}

/// Whether an agent reported successfully on a firing.
async fn agent_reported(firing: &Build) -> laravel::Result<bool> {
    Ok(AgentRun::query()
        .filter(AgentRun::build_id.eq(firing.id) & AgentRun::status.eq(AgentStatus::Succeeded))
        .first()
        .await?
        .is_some())
}
