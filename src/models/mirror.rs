use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Repository;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Forge {
    Github,
    Gitlab,
    Bitbucket,
    Gitea,
}

#[model]
pub struct Mirror {
    pub id: u64,
    pub repository_id: u64,
    pub forge: Forge,
    pub remote: String,
    /// The branch the mirror keeps in sync; the default branch by default.
    pub branch: String,
    #[serde(skip)]
    pub token: Encrypted<String>,
    pub enabled: bool,
    pub last_synced_at: Option<Timestamp>,
    /// The last failed sync's error, shown inline; cleared by a success.
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub repository: BelongsTo<Repository>,
}

impl Mirror {
    /// The remote's host, such as `gitea.example.com`.
    fn host(&self) -> &str {
        self.remote
            .split_once('/')
            .map(|(host, _)| host)
            .unwrap_or(&self.remote)
    }

    /// The account that owns the repository on the forge, from `host/owner/repo`.
    fn owner(&self) -> &str {
        self.remote.split('/').nth(1).unwrap_or_default()
    }

    /// The URL `git push` runs against, with no credentials in it: the
    /// token reaches git through a credential helper's environment, so it
    /// never shows in the machine's process list.
    pub fn clean_url(&self) -> String {
        format!("https://{}.git", self.remote)
    }

    /// The username the credential helper hands git, per forge.
    pub fn credential_user(&self) -> String {
        match self.forge {
            Forge::Github => "x-access-token".to_owned(),
            Forge::Gitlab => "oauth2".to_owned(),
            Forge::Bitbucket => "x-token-auth".to_owned(),
            // Gitea authenticates basic auth with the account's own
            // username, which is typically the repository owner.
            Forge::Gitea => self.owner().to_owned(),
        }
    }

    /// The build state name the forge's status API expects.
    pub fn status_state(&self, state: &str) -> &'static str {
        match self.forge {
            Forge::Bitbucket => match state {
                "success" => "SUCCESSFUL",
                "failure" => "FAILED",
                _ => "INPROGRESS",
            },
            Forge::Gitlab => match state {
                "failure" => "failed",
                "success" => "success",
                _ => "pending",
            },
            // GitHub and Gitea share the state vocabulary.
            _ => match state {
                "success" => "success",
                "failure" => "failure",
                _ => "pending",
            },
        }
    }

    /// The API base URL build statuses are posted to.
    pub fn status_api_base(&self) -> String {
        match self.forge {
            Forge::Github => "https://api.github.com".to_owned(),
            Forge::Bitbucket => "https://api.bitbucket.org".to_owned(),
            // GitLab and Gitea serve their APIs from the instance itself.
            _ => format!("https://{}", self.host()),
        }
    }
}

#[factory(Mirror)]
pub struct MirrorFactory;

impl MirrorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Mirror> {
        create!(Mirror {
            last_error: None,
            repository_id: 1,
            forge: Forge::Github,
            remote: format!("{}/{}", fake.word(), fake.word()),
            branch: "main".to_owned(),
            token: "mirror-token".to_owned(),
            enabled: true,
        })
    }
}
