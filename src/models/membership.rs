use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Write,
    Read,
}

#[model]
pub struct Membership {
    pub id: u64,
    pub repository_id: u64,
    pub user_id: u64,
    pub role: Role,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

#[factory(Membership)]
pub struct MembershipFactory;

impl MembershipFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Membership> {
        create!(Membership {
            repository_id: 1,
            user_id: 1,
            role: Role::Write,
        })
    }

    pub fn admin(self) -> Self {
        self.state(|membership, _| membership.role(Role::Admin))
    }

    pub fn read(self) -> Self {
        self.state(|membership, _| membership.role(Role::Read))
    }
}
