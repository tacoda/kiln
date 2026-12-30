use laravel::db::Json;
use laravel::model::model;
use laravel::time::Timestamp;

/// The singleton row of instance-level settings (D1/D5): the registration
/// policy an admin edits. The migration seeds one row with open registration
/// and no domain allowlist, so an upgraded instance keeps its behavior until
/// an admin changes it (K4).
#[model]
pub struct InstanceSetting {
    pub id: u64,
    pub registration_mode: String,
    pub allowed_domains: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl InstanceSetting {
    /// The current instance settings: the singleton row the migration
    /// seeds, or the default (open registration, empty domain allowlist)
    /// when no row exists yet.
    pub async fn current() -> laravel::Result<Self> {
        if let Some(setting) = Self::query().first().await? {
            return Ok(setting);
        }

        Ok(Self {
            id: 0,
            registration_mode: "open".to_owned(),
            allowed_domains: Json(vec![]),
            created_at: laravel::now().into(),
            updated_at: laravel::now().into(),
            __connection: Default::default(),
        })
    }
}
