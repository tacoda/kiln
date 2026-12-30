use crate::models::{ChangeRequest, Repository, User};
use crate::support;
use crate::workflows::definition;

/// Creates a change request that adds or updates a workflow file on the
/// default branch. The TOML is validated first, written into the worktree,
/// committed, and backed by a configuration check, so the change lands through
/// the same evidence gate as any other.
pub async fn create_workflow(
    repository: &Repository,
    author: &User,
    name: &str,
    toml: &str,
) -> laravel::Result<(ChangeRequest, u64)> {
    let path = format!(".kiln/workflows/{name}.toml");

    definition::parse(&path, toml)?;

    let default_branch = support::default_branch(repository.id).await?;

    let existing = support::workflow_files(repository.id, &default_branch)
        .await?
        .iter()
        .any(|(existing, _)| existing == &path);

    let title = if existing {
        format!("Update workflow: {name}")
    } else {
        format!("Add workflow: {name}")
    };

    let body = if existing {
        format!("Updates `{path}` on the default branch through the workflow builder.")
    } else {
        format!("Adds `{path}` on the default branch through the workflow builder.")
    };

    let change_request = crate::actions::open_change_request(repository, author, &title, &Some(body), None).await?;

    support::write_worktree_file(&change_request, &path, toml).await?;

    support::commit_worktree_as(&change_request, &title, &author.name, &author.email).await?;

    let build_id = support::fire_config_check(&change_request, &path).await?;

    crate::actions::record_journey(
        repository,
        if existing {
            "workflow.updated"
        } else {
            "workflow.created"
        },
        &format!(
            "{} as change request #{} — checks firing as firing #{}",
            title, change_request.number, build_id
        ),
        Some(&change_request),
        None,
        None,
        Some(author),
    )
    .await?;

    Ok((change_request, build_id))
}
