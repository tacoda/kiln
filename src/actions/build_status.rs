use laravel::http::client;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Build, Forge, Mirror};

/// Reports a build's state on the GitHub commit, when the repository has an
/// enabled GitHub mirror. Repositories without a mirror skip this silently.
pub async fn report(build: &Build, state: &str, description: &str) -> laravel::Result<()> {
    let Some(mirror) = Mirror::query()
        .filter(
            Mirror::repository_id.eq(build.repository_id)
                & Mirror::forge.eq(Forge::Github)
                & Mirror::enabled.eq(true),
        )
        .first()
        .await?
    else {
        return Ok(());
    };

    let repo = mirror.remote.trim_start_matches("github.com/");

    client::post("https://api.github.com/repos/{repo}/statuses/{sha}")
        .url_parameters([("repo", repo), ("sha", build.sha.as_str())])
        .token(&mirror.token)
        .json(json!({
            "state": state,
            "context": "kiln/build",
            "description": description,
        }))
        .ensure_successful()
        .retry(3, 500.milliseconds())
        .await?;

    Ok(())
}
