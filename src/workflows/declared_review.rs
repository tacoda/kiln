use crate::support;

/// The review policy a branch's workflow files declare for landing. An
/// explicit `[review]` table merged across the files is authoritative; without
/// one, the legacy kiln/agent declared review applies.
#[derive(Clone, Copy, Debug)]
pub struct ReviewPolicy {
    /// The explicit `[review]` merged across all workflow files on the
    /// branch: (approvals, agent). Present => authoritative.
    pub explicit: Option<(u64, bool)>,
    /// Legacy: any workflow file on the branch has a kiln/agent step.
    pub legacy_declared: bool,
}

/// Reads the review policy the workflow files on a branch declare. Files
/// that don't parse declare nothing here — they fail their firing loudly on
/// their own.
pub async fn policy(repository_id: u64, branch: &str) -> laravel::Result<ReviewPolicy> {
    let mut explicit: Option<(u64, bool)> = None;
    let mut legacy_declared = false;

    for (path, contents) in support::workflow_files(repository_id, branch).await? {
        // A broken workflow fails its firing loudly on its own; here it
        // simply declares nothing.
        let Ok(workflow) = crate::workflows::definition::parse(&path, &contents) else {
            continue;
        };

        if let Some(review) = &workflow.review
            && let Some(approvals) = review.approvals
        {
            let agent = review.agent.unwrap_or(false);

            explicit = Some(match explicit {
                Some((max_approvals, any_agent)) => (max_approvals.max(approvals), any_agent || agent),
                None => (approvals, agent),
            });
        }

        if workflow
            .jobs
            .into_values()
            .any(|job| job.steps.iter().any(|step| step.uses.as_deref() == Some("kiln/agent")))
        {
            legacy_declared = true;
        }
    }

    Ok(ReviewPolicy {
        explicit,
        legacy_declared,
    })
}
