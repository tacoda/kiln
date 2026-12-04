use laravel::auth::{Authenticatable, RememberToken};
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::support::AgentConfig;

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
    pub llm_provider: Option<String>,
    pub llm_base_url: Option<String>,
    #[serde(skip)]
    pub llm_api_key: Option<Encrypted<String>>,
    pub llm_model: Option<String>,
    /// What agents dispatched by this user may do: enabled tools and external
    /// MCP servers. Absent means the defaults.
    pub agent_config: Option<Json<AgentConfig>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
