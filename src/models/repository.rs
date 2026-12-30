use laravel::auth::policy;
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Build, ChangeRequest, Issue, Membership, Role, User};

#[model]
pub struct Repository {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub commands: Json<Vec<String>>,
    /// An archived repository is read-only: every write path refuses it.
    pub archived: bool,
    /// The repository's own LLM provider, configured by an admin in repository
    /// settings. Agent runs on the repository resolve this credential first,
    /// before the dispatching user's. The key is stored encrypted and never
    /// serialized to the browser.
    pub llm_provider: Option<String>,
    pub llm_base_url: Option<String>,
    #[serde(skip)]
    pub llm_api_key: Option<Encrypted<String>>,
    pub llm_model: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub builds: HasMany<Build>,
    #[has_many]
    pub issues: HasMany<Issue>,
    #[has_many]
    pub change_requests: HasMany<ChangeRequest>,
    #[has_many]
    pub members: HasMany<Membership>,
}

impl Repository {
    /// Whether `name` is a sample repository's name: `sample` or
    /// `sample-<digits>`. The single owner of the rule — the sample action and
    /// the page handlers read it instead of re-deriving the pattern.
    pub fn is_sample(name: &str) -> bool {
        if name == "sample" {
            return true;
        }

        name.strip_prefix("sample-")
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|digit| digit.is_ascii_digit()))
    }

    /// Archived repositories are read-only: change requests, runs, agent
    /// dispatch, discussion, branch writes, and pushes all refuse them.
    pub fn ensure_writable(&self) -> laravel::Result<()> {
        if self.archived {
            return Err(crate::support::refused(format!(
                "'{}' is archived and read-only — unarchive it to make changes",
                self.name
            ))
            .into());
        }

        Ok(())
    }
}

pub struct RepositoryPolicy;

#[policy]
impl RepositoryPolicy {
    pub async fn view(user: &User, repository: &Repository) -> laravel::Result<bool> {
        Ok(repository.user_id == user.id || Self::role_of(user, repository).await?.is_some())
    }

    pub async fn write(user: &User, repository: &Repository) -> laravel::Result<bool> {
        Ok(repository.user_id == user.id
            || matches!(
                Self::role_of(user, repository).await?,
                Some(Role::Admin) | Some(Role::Write)
            ))
    }

    pub async fn admin(user: &User, repository: &Repository) -> laravel::Result<bool> {
        Ok(repository.user_id == user.id || matches!(Self::role_of(user, repository).await?, Some(Role::Admin)))
    }

    async fn role_of(user: &User, repository: &Repository) -> laravel::Result<Option<Role>> {
        Membership::query()
            .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(user.id))
            .first()
            .await?
            .map(|membership| Ok(membership.role))
            .transpose()
    }
}

#[factory(Repository)]
pub struct RepositoryFactory;

impl RepositoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Repository> {
        create!(Repository {
            archived: false,
            user_id: 1,
            name: fake.word(),
            description: Some(fake.sentence()),
            commands: (Json(vec!["echo building".to_owned(), "echo testing".to_owned()])),
        })
    }
}
