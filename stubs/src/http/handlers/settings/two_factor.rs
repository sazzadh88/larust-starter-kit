use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::two_factor;
use crate::models::User;

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let secret = user.two_factor_secret.as_deref();

    let qr_code_svg = match secret {
        Some(secret) if !user.has_two_factor_enabled() => Some(two_factor::qr_code_svg(&user, secret)?),
        _ => None,
    };

    Ok(inertia::render(
        "settings/TwoFactor",
        props! {
            enabled => user.has_two_factor_enabled(),
            qrCodeSvg => qr_code_svg,
            setupKey => secret.filter(|_| !user.has_two_factor_enabled()),
            recoveryCodes => user.two_factor_recovery_codes.as_deref(),
        },
    ))
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_two_factor_enabled() {
        update!(user {
            two_factor_secret: two_factor::generate_secret(),
            two_factor_recovery_codes: two_factor::generate_recovery_codes(),
            two_factor_confirmed_at: None::<Timestamp>,
        })
        .await?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    Ok(Redirect::back().with("status", "Two-factor authentication disabled."))
}
