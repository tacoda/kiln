use crate::support;

/// Whether the workflow files on a branch declare an agent review step —
/// the evidence a landing must show before the base branch accepts the change.
pub async fn declared(repository_id: u64, branch: &str) -> laravel::Result<bool> {
    for (path, contents) in support::workflow_files(repository_id, branch).await? {
        // A broken workflow fails its firing loudly on its own; here it
        // simply declares nothing.
        let Ok(workflow) = crate::workflows::definition::parse(&path, &contents) else {
            continue;
        };

        if workflow
            .jobs
            .into_values()
            .any(|job| job.steps.iter().any(|step| step.uses.as_deref() == Some("kiln/agent")))
        {
            return Ok(true);
        }
    }

    Ok(false)
}
