use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Membership, Repository, RepositoryPolicy, Role, User};
use crate::support;

#[laravel::input]
#[validate(authenticated)]
pub struct NewMember {
    #[validate(required, email)]
    email: String,
    #[validate(required, one_of("read", "write", "admin"))]
    role: String,
}

pub async fn store(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<NewMember>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    let role = match input.role.as_str() {
        "read" => Role::Read,
        "admin" => Role::Admin,
        _ => Role::Write,
    };

    let Some(person) = User::first_where(User::email.eq(input.email.trim().to_lowercase())).await? else {
        return Err(support::refused("no account uses that email — ask them to register on this kiln first").into());
    };

    if person.id == repository.user_id {
        return Err(support::refused("the repository owner already has access").into());
    }

    if let Some(mut membership) = Membership::query()
        .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(person.id))
        .first()
        .await?
    {
        let previous = membership.role;

        update!(membership { role: role }).await?;

        crate::actions::record_journey(
            &repository,
            "member.role_changed",
            &format!(
                "{} changed {}'s role from {} to {}",
                user.name,
                person.name,
                format!("{previous:?}").to_lowercase(),
                input.role
            ),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    } else {
        create!(Membership {
            repository_id: repository.id,
            user_id: person.id,
            role: role,
        })
        .await?;

        crate::actions::record_journey(
            &repository,
            "member.added",
            &format!("{} added {} as {}", user.name, person.name, input.role),
            None,
            None,
            None,
            Some(&user),
        )
        .await?;
    }

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RemovedMember {
    #[validate(required)]
    user_id: u64,
}

pub async fn destroy(
    user: Authenticated<User>,
    repository: Repository,
    Valid(input): Valid<RemovedMember>,
) -> laravel::Result<Redirect> {
    user.authorize(RepositoryPolicy::admin, &repository).await?;

    if input.user_id == repository.user_id {
        return Err(support::refused("the owner cannot be removed from their own repository").into());
    }

    let Some(membership) = Membership::query()
        .filter(Membership::repository_id.eq(repository.id) & Membership::user_id.eq(input.user_id))
        .first()
        .await?
    else {
        return Err(support::refused("that person is not a member").into());
    };

    let person = membership.user().first().await?;

    membership.delete().await?;

    crate::actions::record_journey(
        &repository,
        "member.removed",
        &format!(
            "{} removed {}",
            user.name,
            person
                .map(|person| person.name)
                .unwrap_or_else(|| "a member".to_owned())
        ),
        None,
        None,
        None,
        Some(&user),
    )
    .await?;

    Ok(redirect!(crate::http::handlers::repositories::show, &repository))
}
