use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Build;

/// One file a job kept from its working directory, stored under the run.
#[model]
pub struct BuildArtifact {
    pub id: u64,
    pub build_id: u64,
    pub job: String,
    pub path: String,
    pub size: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub build: BelongsTo<Build>,
}

#[factory(BuildArtifact)]
pub struct BuildArtifactFactory;

impl BuildArtifactFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<BuildArtifact> {
        create!(BuildArtifact {
            build_id: 1,
            job: "build".to_owned(),
            path: "dist/app".to_owned(),
            size: 42,
        })
    }
}
