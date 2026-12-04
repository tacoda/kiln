use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Forge, Mirror, Repository, RepositoryPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewMirror {
    #[validate(required, one_of("github", "gitlab", "bitbucket", "gitea"))]
    forge: String,
    #[validate(required, regex(r"\A[\w.-]+/[\w.-]+\z"))]
    remote: String,
    #[validate(required)]
    token: String,
    branch: Option<String>,
}

pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewMirror>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let forge = match input.forge.as_str() {
        "gitlab" => Forge::Gitlab,
        "bitbucket" => Forge::Bitbucket,
        "gitea" => Forge::Gitea,
        _ => Forge::Github,
    };

    if let Some(mut mirror) = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id))
        .first()
        .await?
    {
        update!(mirror {
            forge: forge,
            remote: &input.remote,
            branch: input.branch.as_deref().unwrap_or("main"),
            token: &input.token,
            enabled: true,
        })
        .await?;
    } else {
        create!(Mirror {
            repository: &repository,
            forge,
            remote: &input.remote,
            branch: input.branch.as_deref().unwrap_or("main"),
            token: &input.token,
            enabled: true,
        })
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

pub async fn destroy(user: Authenticated<User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if let Some(mut mirror) = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id))
        .first()
        .await?
    {
        update!(mirror { enabled: false }).await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}
