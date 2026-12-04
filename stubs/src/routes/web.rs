use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::auth::{
    new_password, password_confirmation, password_reset_link, registration, session, two_factor_challenge,
};
use crate::http::handlers::settings::{
    devices, password, profile, recovery_codes, two_factor, two_factor_confirmation,
};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::require_password_confirmation;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::create);
        route.post("/register", registration::store);

        route.get("/login", session::create);
        route.post("/login", session::store);

        route.get("/two-factor-challenge", two_factor_challenge::create);
        route
            .post("/two-factor-challenge", two_factor_challenge::store)
            .middleware(Throttle::per_minute(5).bucket("two-factor"));

        route.get("/forgot-password", password_reset_link::create);
        route
            .post("/forgot-password", password_reset_link::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));

        route.get("/reset-password/{token}", new_password::create);
        route.post("/reset-password", new_password::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);
        route.get("/dashboard", dashboard::show);

        route.get("/confirm-password", password_confirmation::create);
        route
            .post("/confirm-password", password_confirmation::store)
            .middleware(Throttle::per_minute(6).bucket("password-confirm"));

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
        route.delete("/settings/profile", profile::destroy);

        route.get("/settings/password", password::edit);
        route
            .put("/settings/password", password::update)
            .middleware(Throttle::per_minute(6).bucket("password-update"));

        route.get("/settings/devices", devices::index);
        route.delete("/settings/devices", devices::destroy);

        route.middleware(require_password_confirmation).group(|route| {
            route.get("/settings/two-factor", two_factor::show);
            route.post("/settings/two-factor", two_factor::store);
            route.delete("/settings/two-factor", two_factor::destroy);
            route.post("/settings/two-factor/confirmation", two_factor_confirmation::store);
            route.post("/settings/two-factor/recovery-codes", recovery_codes::store);
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
