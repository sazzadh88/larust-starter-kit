use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use totp_rs::{Builder, Secret};

const SECRET: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

fn current_code() -> String {
    Builder::new()
        .with_secret(Secret::try_from_base32(SECRET).unwrap())
        .build()
        .unwrap()
        .generate_current()
        .to_string()
}

fn password_confirmed() -> serde_json::Value {
    json!({ "auth": { "password_confirmed_at": laravel::now() } })
}

async fn two_factor_user() -> laravel::Result<User> {
    create!(User::factory() {
        password: "password",
        two_factor_secret: SECRET,
        two_factor_recovery_codes: vec!["first-code".to_owned(), "second-code".to_owned()],
        two_factor_confirmed_at: laravel::now(),
    })
    .await
}

#[laravel::test]
async fn two_factor_settings_require_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/confirm-password");

    Ok(())
}

#[laravel::test]
async fn users_can_confirm_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect()
        .assert_session_present("auth.password_confirmed_at");

    app.post("/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong")])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn users_can_enable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/two-factor")
        .acting_as(&user)
        .with_session(password_confirmed())
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert!(user.two_factor_secret.is_some());
    assert_eq!(user.two_factor_recovery_codes.as_deref().map(Vec::len), Some(8));
    assert!(!user.has_two_factor_enabled());

    app.get("/settings/two-factor")
        .acting_as(&user)
        .with_session(password_confirmed())
        .await
        .assert_inertia()
        .component("settings/TwoFactor")
        .has("qrCodeSvg")
        .has("setupKey");

    Ok(())
}

#[laravel::test]
async fn users_can_confirm_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { two_factor_secret: SECRET }).await?;

    app.post("/settings/two-factor/confirmation")
        .acting_as(&user)
        .with_session(password_confirmed())
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"]);

    app.post("/settings/two-factor/confirmation")
        .acting_as(&user)
        .with_session(password_confirmed())
        .form([("code", current_code().as_str())])
        .await
        .assert_redirect();

    assert!(User::find_or_fail(user.id).await?.has_two_factor_enabled());

    Ok(())
}

#[laravel::test]
async fn users_can_disable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = two_factor_user().await?;

    app.delete("/settings/two-factor")
        .acting_as(&user)
        .with_session(password_confirmed())
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert!(user.two_factor_secret.is_none());
    assert!(!user.has_two_factor_enabled());

    Ok(())
}

#[laravel::test]
async fn two_factor_users_must_pass_the_challenge_to_log_in(app: Application) -> laravel::Result<()> {
    let user = two_factor_user().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", current_code().as_str())])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn recovery_codes_log_in_once(app: Application) -> laravel::Result<()> {
    let user = two_factor_user().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("recovery_code", "first-code")])
        .await
        .assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(
        user.two_factor_recovery_codes.as_deref(),
        Some(&vec!["second-code".to_owned()])
    );

    Ok(())
}

#[laravel::test]
async fn the_challenge_needs_a_pending_login(app: Application) {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
}
