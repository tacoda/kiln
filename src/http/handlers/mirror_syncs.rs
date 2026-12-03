use laravel::prelude::*;

use crate::http::handlers::repositories;
use crate::models::{Mirror, Repository, RepositoryPolicy};
use crate::workflows::SyncMirror;

/// Kicks off a mirror sync for one repository right now.
pub async fn store(user: Authenticated<crate::models::User>, repository: Repository) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if let Some(mirror) = Mirror::query()
        .filter(Mirror::repository_id.eq(repository.id) & Mirror::enabled.eq(true))
        .first()
        .await?
    {
        SyncMirror { mirror_id: mirror.id }.start().await?;
    }

    Ok(redirect!(repositories::show, &repository))
}
