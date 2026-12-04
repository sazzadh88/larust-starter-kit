use laravel::cache;
use laravel::prelude::*;
use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Builder, Secret, Totp};

use crate::models::User;

pub fn generate_secret() -> String {
    Secret::generate().to_base32()
}

pub fn generate_recovery_codes() -> Vec<String> {
    (0..8)
        .map(|_| format!("{}-{}", str::random(10), str::random(10)))
        .collect()
}

pub fn qr_code_svg(user: &User, secret: &str) -> laravel::Result<String> {
    let url = totp(user, secret)?.to_url()?;

    Ok(QrCode::new(url)?
        .render::<svg::Color>()
        .min_dimensions(192, 192)
        .build())
}

/// Checks a code from the user's authenticator app, accepting each time step only once (RFC 6238 §5.2)...
pub async fn verify(user: &User, secret: &str, code: &str) -> laravel::Result<bool> {
    let Some(step) = totp(user, secret)?.check_current(code.trim()) else {
        return Ok(false);
    };

    cache::add(&format!("two-factor:{}:{step}", user.id), true, 2.minutes()).await
}

fn totp(user: &User, secret: &str) -> laravel::Result<Totp> {
    Ok(Builder::new()
        .with_secret(Secret::try_from_base32(secret)?)
        .with_account_name(user.email.as_str())
        .with_issuer(Some(laravel::config().app.name.as_str()))
        .build()?)
}
