use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/Profile", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: &form.name,
        email: &form.email
    })
    .await?;

    Ok(Redirect::back().with("status", "Profile updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    _: Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
