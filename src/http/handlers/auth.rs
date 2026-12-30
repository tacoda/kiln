use laravel::auth::Auth;
use laravel::db::{self, AnyTransaction};
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};

use crate::http::handlers::dashboard;
use crate::models::{InstanceSetting, Invite, InviteConsumed, User};

#[laravel::auth::page(login)]
pub async fn show_login(request: Request) -> laravel::Result<Page> {
    // A refused login leaves its decision label in the session, so the page
    // it redirects back to can show it (O20).
    let login_refusal: Option<String> = request.session()?.pull("login_refusal");

    Ok(inertia::render("Auth/Login", props! { login_refusal }))
}

/// The `?invite=` query parameter both register routes carry (F317/F318): the
/// plain invite token from a flashed `/register?invite=kiln_invite_...` link.
#[laravel::query]
pub struct RegisterQuery {
    invite: Option<String>,
}

/// The non-empty invite token of a request, if it carries one.
fn invite_token(query: &RegisterQuery) -> Option<String> {
    query.invite.clone().filter(|token| !token.trim().is_empty())
}

/// What an invite token contributes to the registration decision (D5): a
/// valid invite authorizes registration in any mode, anything else — used,
/// revoked, expired, or bound to another email — refuses as invite-invalid.
/// Without a registering email (on the register page itself) only the
/// invite's own state decides, not its email binding.
async fn invite_state(token: &str, email: Option<&str>) -> laravel::Result<InviteState> {
    let Some(invite) = Invite::find_by_token(token).await? else {
        return Ok(InviteState::Invalid);
    };

    let valid = match email {
        Some(email) => invite.is_valid_for(email),
        None => invite.is_open(),
    };

    Ok(if valid {
        InviteState::Valid
    } else {
        InviteState::Invalid
    })
}

pub async fn show_register(query: Query<RegisterQuery>, request: Request) -> laravel::Result<Page> {
    let settings = InstanceSetting::current().await?;

    let invite = invite_token(&query);

    let state = match &invite {
        Some(token) => Some(invite_state(token, None).await?),
        None => None,
    };

    // A refused registration attempt leaves its decision label in the
    // session, so the page it redirects back to can show it; without an
    // invite, a closed or invite-only instance refuses every visit of the
    // register page, while open mode keeps the form (the domain allowlist is
    // decided per submitted email, in `register`). An invite token decides
    // per token: valid shows the form in any mode, invalid shows
    // invite-invalid.
    let attempted: Option<String> = request.session()?.pull("registration_refusal");
    let refusal = attempted.or_else(|| {
        registration_decision(&settings.registration_mode, &settings.allowed_domains.0, state, None)
            .refusal()
            .map(|label| label.to_owned())
    });

    Ok(inertia::render(
        "Auth/Register",
        props! {
            registration_mode => settings.registration_mode,
            registration_refusal => refusal,
            invite,
        },
    ))
}

/// What an invite token contributes to the registration decision (D5): a
/// valid invite authorizes registration in any mode, anything else — used,
/// revoked, expired, or bound to another email — refuses as invite-invalid.
/// The invite slice owns the invite model and maps its rows to these states.
pub enum InviteState {
    Valid,
    Invalid,
}

/// L3: the outcome of the registration policy for one registration attempt,
/// labeled by the decision, never by message text.
pub enum RegistrationDecision {
    Allow,
    RefuseClosed,
    RefuseInviteRequired,
    RefuseDomain,
    RefuseInviteInvalid,
}

impl RegistrationDecision {
    /// The label the register page shows for the refusal.
    pub fn label(&self) -> &'static str {
        match self {
            RegistrationDecision::Allow => "allow",
            RegistrationDecision::RefuseClosed => "registration-closed",
            RegistrationDecision::RefuseInviteRequired => "invite-required",
            RegistrationDecision::RefuseDomain => "domain-not-allowed",
            RegistrationDecision::RefuseInviteInvalid => "invite-invalid",
        }
    }

    /// The refusal label, or `None` when registration is allowed.
    pub fn refusal(&self) -> Option<&'static str> {
        match self {
            RegistrationDecision::Allow => None,
            decision => Some(decision.label()),
        }
    }
}

/// D5/L3: the pure registration-policy decision over the stored mode, the
/// allowed-domain list, an optional invite state, and the registering email
/// (`None` when no email is known yet, as on the register page itself). A
/// valid invite allows any mode; without an invite, registration is allowed
/// only in open mode and, when the allowlist is non-empty, only for an email
/// whose domain is listed.
pub fn registration_decision(
    mode: &str,
    allowed_domains: &[String],
    invite: Option<InviteState>,
    email: Option<&str>,
) -> RegistrationDecision {
    if let Some(invite) = invite {
        return match invite {
            InviteState::Valid => RegistrationDecision::Allow,
            InviteState::Invalid => RegistrationDecision::RefuseInviteInvalid,
        };
    }

    match mode {
        "closed" => RegistrationDecision::RefuseClosed,
        "invite" => RegistrationDecision::RefuseInviteRequired,
        _ => {
            if let Some(email) = email
                && !allowed_domains.is_empty()
                && !domain_allowed(allowed_domains, email)
            {
                return RegistrationDecision::RefuseDomain;
            }
            RegistrationDecision::Allow
        }
    }
}

/// Whether the email's domain is on the allowlist (compared
/// case-insensitively on the part after the last `@`).
fn domain_allowed(allowed_domains: &[String], email: &str) -> bool {
    let Some((_, domain)) = email.rsplit_once('@') else {
        return false;
    };

    allowed_domains
        .iter()
        .any(|allowed| allowed.eq_ignore_ascii_case(domain))
}

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

/// Five failed attempts per minute per email and IP address, cleared on success.
pub async fn login(auth: Auth<User>, login: ValidRequest<Credentials>) -> laravel::Result<Redirect> {
    // L5/F124: a disabled account may not sign in, even with the correct
    // password — refuse before the attempt, and leave the account-disabled
    // label in the session for the login page the refusal lands on.
    if let Some(account) = User::first_where(User::email.eq(&login.email)).await?
        && account.disabled_at.is_some()
    {
        login
            .request()
            .session()?
            .put("login_refusal", "account-disabled");
        return Ok(Redirect::back().with_errors(InvalidInput::new().with("login", "account-disabled")));
    }

    let limit = Limit::per_minute(5);

    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth.attempt(&login.email, &login.password).await {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
}

pub async fn register(
    auth: Auth<User>,
    query: Query<RegisterQuery>,
    input: ValidRequest<NewUser>,
) -> laravel::Result<Redirect> {
    let settings = InstanceSetting::current().await?;

    // The invite token rides the query string of GET+POST /register; a valid
    // invite authorizes any mode, an invalid one refuses as invite-invalid
    // (D5/L3).
    let invite = invite_token(&query);
    let state = match &invite {
        Some(token) => Some(invite_state(token, Some(&input.email)).await?),
        None => None,
    };

    // The registration policy is decided before any write, so a refused
    // attempt creates no account; it redirects back with the decision label
    // as a validation error and leaves the label in the session for the
    // register page it lands on.
    let decision = registration_decision(
        &settings.registration_mode,
        &settings.allowed_domains.0,
        state,
        Some(&input.email),
    );

    if let Some(label) = decision.refusal() {
        input.request().session()?.put("registration_refusal", label);
        return Ok(Redirect::back().with_errors(InvalidInput::new().with("registration", label)));
    }

    let invite_row = match &invite {
        Some(token) => Invite::find_by_token(token).await?,
        None => None,
    };

    let registration = db::transaction(async |tx| {
        let mut user = create!(User {
            name: &input.name,
            email: &input.email,
            email_verified_at: laravel::now(),
            password: &input.password,
        })
        .await?;

        bootstrap_admin(tx, &mut user).await?;

        // D6/L1: the invite is consumed by one atomic conditional UPDATE in
        // the same transaction as the account creation, so one invite never
        // authorizes two accounts — not even under two racing registrations.
        if let Some(invite) = &invite_row {
            if !invite.consume(tx, user.id).await? {
                return Err(InviteConsumed.into());
            }
        }

        Ok(user)
    })
    .await;

    let user = match registration {
        Ok(user) => user,
        // A racing registration consumed the invite first: roll back (the
        // transaction already did) and refuse with the invite-invalid label.
        Err(error) if error.downcast_ref::<InviteConsumed>().is_some() => {
            let label = RegistrationDecision::RefuseInviteInvalid.label();
            input.request().session()?.put("registration_refusal", label);
            return Ok(Redirect::back().with_errors(InvalidInput::new().with("registration", label)));
        }
        Err(error) => return Err(error),
    };

    auth.login(&user).remember(true).await?;

    Ok(redirect!(dashboard::show))
}

/// D2: on a fresh install the first registered user becomes the instance
/// admin — promote the new user while no admin exists yet.
async fn bootstrap_admin(tx: &mut AnyTransaction<'_>, new_user: &mut User) -> laravel::Result<()> {
    let admins = db::query!(tx, "SELECT COUNT(*) FROM users WHERE is_admin = TRUE")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    if admins == 0 {
        new_user.update().is_admin(true).await?;
    }

    Ok(())
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(crate::http::handlers::auth::show_login))
}
