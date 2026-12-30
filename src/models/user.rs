use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::support::{AgentConfig, NotificationCategory, NotificationPreferences};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// The SHA-256 of the user's git access token; the token itself is never
    /// stored.
    #[serde(skip)]
    pub git_token_hash: Option<String>,
    /// Whether the account is the instance admin (D3); the migration makes
    /// the oldest existing user admin and registration bootstraps the first.
    #[default]
    pub is_admin: bool,
    /// When the account was disabled; null means active (D4).
    pub disabled_at: Option<Timestamp>,
    pub llm_provider: Option<String>,
    pub llm_base_url: Option<String>,
    #[serde(skip)]
    pub llm_api_key: Option<Encrypted<String>>,
    pub llm_model: Option<String>,
    /// What agents dispatched by this user may do: enabled tools and external
    /// MCP servers. Absent means the defaults. Never serialized to the
    /// browser: it can hold encrypted MCP auth, which stays on the server.
    #[serde(skip)]
    pub agent_config: Option<Json<AgentConfig>>,
    /// Which notification categories this user wants. Absent means the
    /// defaults: every category on.
    pub notification_preferences: Option<Json<NotificationPreferences>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// Whether notifications in this category reach the user: the stored
    /// preference, or the default (on) when nothing is stored.
    pub fn allows_notification(&self, category: NotificationCategory) -> bool {
        self.notification_preferences
            .as_ref()
            .map(|json| json.allows(category))
            .unwrap_or(true)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    /// The instance-admin ability: every /admin route and action authorizes
    /// with this, aborting 403 for non-admins (D3/K6).
    pub async fn admin(user: &User) -> laravel::Result<bool> {
        Ok(user.is_admin)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }
}
