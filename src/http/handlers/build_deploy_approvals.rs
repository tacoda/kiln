use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Valid;
use laravel::workflow::{self, Resumed};

use crate::http::handlers::builds;
use crate::models::{Build, DeployApproval, RepositoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewDeployDecision {
    #[validate(required, max_length(64))]
    job: String,
    #[validate(required, one_of("approved", "rejected"))]
    decision: String,
    #[validate(max_length(500))]
    reason: Option<String>,
}

/// Records a person's decision on a pending deploy gate and resumes the
/// waiting pipeline. The approver and time land on the approval row.
pub async fn store(
    user: Authenticated<User>,
    build: Build,
    Valid(input): Valid<NewDeployDecision>,
) -> laravel::Result<Redirect> {
    let repository = build.repository().first_or_fail().await?;

    // Knowing the repository is the floor; the gate's role decides the rest.
    user.authorize(RepositoryPolicy::view, &repository).await?;

    let mut approval = DeployApproval::query()
        .filter(
            DeployApproval::build_id.eq(build.id)
                & DeployApproval::job.eq(&input.job)
                & DeployApproval::decision.eq("pending"),
        )
        .first_or_fail()
        .await?;

    // The gate names the role it expects: a deploy gate and a person step
    // defaulting to write, a person step may ask for read or admin.
    match approval.role.as_deref() {
        Some("read") => {}
        Some("admin") => user.authorize(RepositoryPolicy::admin, &repository).await?,
        _ => user.authorize(RepositoryPolicy::write, &repository).await?,
    }

    let value = if input.decision == "approved" {
        "approved".to_owned()
    } else {
        format!("rejected:{}", input.reason.as_deref().unwrap_or("no reason given"))
    };

    update!(approval {
        user_id: Some(user.id),
        decision: input.decision.clone(),
        decided_at: Some(laravel::now()),
    })
    .await?;

    // A gate with a role is a person step; a gate without one is a deploy
    // gate. The token follows the gate, not the route.
    let token = match approval.role.as_deref() {
        Some(_) => format!("builds.{}.person.{}", build.id, input.job),
        None => format!("builds.{}.deploy.{}", build.id, input.job),
    };

    if workflow::resume(token, value).await? == Resumed::NotFound {
        return Err(crate::support::refused("that gate is no longer waiting").into());
    }

    // The decision rides the record: who decided, which role the gate asked
    // for, and why.
    let (kind, summary) = match input.decision.as_str() {
        "approved" => (
            "deploy.approved",
            format!(
                "{} approved deploy job `{}`{}",
                user.name,
                input.job,
                approval
                    .role
                    .as_ref()
                    .map(|role| format!(" (gate asks for role {role})"))
                    .unwrap_or_default(),
            ),
        ),
        _ => (
            "deploy.rejected",
            format!(
                "{} rejected deploy job `{}`{} — {}",
                user.name,
                input.job,
                approval
                    .role
                    .as_ref()
                    .map(|role| format!(" (gate asks for role {role})"))
                    .unwrap_or_default(),
                input.reason.as_deref().unwrap_or("no reason given"),
            ),
        ),
    };

    crate::actions::record_journey(
        &repository,
        kind,
        &summary,
        None,
        Some(&build),
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(builds::show, &build))
}
