use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_settings(app: Application) {
    app.get("/settings/profile").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", "New@Example.com")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "New Name");
    assert_eq!(user.email, "new@example.com");

    Ok(())
}

#[laravel::test]
async fn users_can_keep_their_own_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .from("/settings/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn users_cannot_take_another_users_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", other.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn accounts_are_not_deleted_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong")])
        .await
        .assert_invalid(&["password"]);

    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .from("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn passwords_are_not_changed_without_the_current_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}
