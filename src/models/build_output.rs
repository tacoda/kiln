use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Build;

/// One named value a job declared as an output, available to jobs that need it.
#[model]
pub struct BuildOutput {
    pub id: u64,
    pub build_id: u64,
    pub job: String,
    pub name: String,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub build: BelongsTo<Build>,
}

#[factory(BuildOutput)]
pub struct BuildOutputFactory;

impl BuildOutputFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<BuildOutput> {
        create!(BuildOutput {
            build_id: 1,
            job: "build".to_owned(),
            name: "version".to_owned(),
            value: "1.0.0".to_owned(),
        })
    }
}
