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
    /// The branch the mirror keeps in sync; the trunk by default.
    pub branch: String,
    #[serde(skip)]
    pub token: Encrypted<String>,
    pub enabled: bool,
    pub last_synced_at: Option<Timestamp>,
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

    /// The URL `git push` authenticates against, per forge.
    pub fn push_url(&self) -> String {
        match self.forge {
            Forge::Github => {
                format!("https://x-access-token:{}@{}.git", *self.token, self.remote)
            }
            Forge::Gitlab => {
                format!("https://oauth2:{}@{}.git", *self.token, self.remote)
            }
            Forge::Bitbucket => {
                format!("https://x-token-auth:{}@{}.git", *self.token, self.remote)
            }
            // Gitea authenticates basic auth with the account's own username,
            // which is typically the repository owner.
            Forge::Gitea => {
                format!("https://{}:{}@{}.git", self.owner(), *self.token, self.remote)
            }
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
            repository_id: 1,
            forge: Forge::Github,
            remote: format!("{}/{}", fake.word(), fake.word()),
            branch: "main".to_owned(),
            token: "mirror-token".to_owned(),
            enabled: true,
        })
    }
}
