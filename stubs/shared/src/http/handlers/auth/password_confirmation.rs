use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::http::middleware::CONFIRMED_AT;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/ConfirmPassword", ())
}

pub async fn store(session: Session, _: Valid<ConfirmPassword>) -> Redirect {
    session.put(CONFIRMED_AT, laravel::now());

    Redirect::intended(dashboard::show, ())
}
