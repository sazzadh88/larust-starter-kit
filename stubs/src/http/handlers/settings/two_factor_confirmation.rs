use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::two_factor;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    let Some(secret) = user.two_factor_secret.as_deref().cloned() else {
        return Ok(Redirect::back());
    };

    if !two_factor::verify(&user, &secret, &form.code).await? {
        invalid!(code => "The provided two factor authentication code was invalid.");
    }

    update!(user {
        two_factor_confirmed_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back().with("status", "Two-factor authentication enabled."))
}
