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

    user.authorize(RepositoryPolicy::write, &repository).await?;

    let mut approval = DeployApproval::query()
        .filter(
            DeployApproval::build_id.eq(build.id)
                & DeployApproval::job.eq(&input.job)
                & DeployApproval::decision.eq("pending"),
        )
        .first_or_fail()
        .await?;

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

    let token = format!("builds.{}.deploy.{}", build.id, input.job);

    if workflow::resume(token, value).await? == Resumed::NotFound {
        return Err(crate::support::refused("that deploy gate is no longer waiting").into());
    }

    Ok(redirect!(builds::show, &build))
}
