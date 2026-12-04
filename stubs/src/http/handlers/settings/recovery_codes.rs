use laravel::model::update;
use laravel::prelude::*;

use crate::actions::two_factor;
use crate::models::User;

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.two_factor_secret.is_some() {
        update!(user {
            two_factor_recovery_codes: two_factor::generate_recovery_codes()
        })
        .await?;
    }

    Ok(Redirect::back())
}
