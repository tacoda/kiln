use laravel::http::client;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Build, Forge, Mirror};

/// Reports a build's state on the mirrored forge's commit, when the
/// repository has an enabled mirror. Repositories without a mirror skip this
/// silently.
pub async fn report(build: &Build, state: &str, description: &str) -> laravel::Result<()> {
    let Some(mirror) = Mirror::query()
        .filter(Mirror::repository_id.eq(build.repository_id) & Mirror::enabled.eq(true))
        .first()
        .await?
    else {
        return Ok(());
    };

    let mut segments = mirror.remote.splitn(3, '/');

    let host = segments.next().unwrap_or_default().to_owned();
    let owner = segments.next().unwrap_or_default().to_owned();
    let repo = segments.next().unwrap_or_default().to_owned();

    // GitLab's status API takes the project as its URL-encoded path.
    let path = format!("{owner}/{repo}");

    let request = match mirror.forge {
        Forge::Github => client::post("https://api.github.com/repos/{owner}/{repo}/statuses/{sha}")
            .url_parameters([("owner", &owner), ("repo", &repo), ("sha", &build.sha)])
            .json(json!({
                "state": mirror.status_state(state),
                "context": "kiln/build",
                "description": description,
            })),
        Forge::Gitlab => client::post("https://{host}/api/v4/projects/{path}/statuses/{sha}")
            .url_parameters([("host", &host), ("path", &path), ("sha", &build.sha)])
            .json(json!({
                "state": mirror.status_state(state),
                "context": "kiln/build",
                "description": description,
            })),
        Forge::Bitbucket => {
            client::post("https://api.bitbucket.org/2.0/repositories/{owner}/{repo}/commit/{sha}/statuses/build")
                .url_parameters([("owner", &owner), ("repo", &repo), ("sha", &build.sha)])
                .json(json!({
                    "state": mirror.status_state(state),
                    "name": "kiln/build",
                    "description": description,
                }))
        }
        Forge::Gitea => client::post("https://{host}/api/v1/repos/{owner}/{repo}/statuses/{sha}")
            .url_parameters([("host", &host), ("owner", &owner), ("repo", &repo), ("sha", &build.sha)])
            .json(json!({
                "state": mirror.status_state(state),
                "context": "kiln/build",
                "description": description,
            })),
    };

    request
        .token(&mirror.token)
        .ensure_successful()
        .retry(3, 500.milliseconds())
        .await?;

    Ok(())
}
