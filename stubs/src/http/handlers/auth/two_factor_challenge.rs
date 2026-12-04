use laravel::auth::Auth;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::two_factor;
use crate::http::handlers::auth::session;
use crate::http::handlers::dashboard;
use crate::models::User;

pub const PENDING_USER: &str = "login.id";
pub const PENDING_REMEMBER: &str = "login.remember";

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    recovery_code: Option<String>,
}

pub async fn create(session: Session) -> Response {
    if !session.has(PENDING_USER) {
        return redirect!(session::create).into_response();
    }

    inertia::render("auth/TwoFactorChallenge", ()).into_response()
}

pub async fn store(
    session: Session,
    auth: Auth<User>,
    Valid(form): Valid<TwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(mut user) = pending_user(&session).await? else {
        return Ok(redirect!(session::create));
    };

    let secret = user.two_factor_secret.as_deref().cloned().unwrap_or_default();

    match (&form.recovery_code, &form.code) {
        (Some(recovery_code), _) if !recovery_code.trim().is_empty() => {
            let mut codes = user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default();

            let Some(index) = codes.iter().position(|code| code == recovery_code.trim()) else {
                invalid!(recovery_code => "The provided two factor recovery code was invalid.");
            };

            codes.remove(index);
            update!(user {
                two_factor_recovery_codes: codes
            })
            .await?;
        }
        (_, Some(code)) if two_factor::verify(&user, &secret, code).await? => {}
        _ => invalid!(code => "The provided two factor authentication code was invalid."),
    }

    let remember = session.pull::<bool>(PENDING_REMEMBER).unwrap_or(false);
    session.forget(PENDING_USER);

    auth.login(&user).remember(remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn pending_user(session: &Session) -> laravel::Result<Option<User>> {
    let Some(id) = session.get::<u64>(PENDING_USER) else {
        return Ok(None);
    };

    Ok(User::find(id).await?.filter(User::has_two_factor_enabled))
}
