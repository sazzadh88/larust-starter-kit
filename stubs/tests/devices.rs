use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn record_session(id: &str, user: &User) -> laravel::Result<()> {
    let user_id = user.id;
    let now = laravel::now();

    db::query!(
        "INSERT INTO sessions (id, user_id, ip_address, user_agent, payload, last_activity)
         VALUES ({id}, {user_id}, '127.0.0.1', 'Mozilla/5.0 (Macintosh; Mac OS X) Chrome/130', '', {now})"
    )
    .insert()
    .await?;

    Ok(())
}

#[laravel::test]
async fn users_can_see_their_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    record_session("laptop", &user).await?;
    record_session("someone-else", &other).await?;

    app.get("/settings/devices")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Devices")
        .has_count("devices", 1);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out_other_devices(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    record_session("laptop", &user).await?;

    app.delete("/settings/devices")
        .from("/settings/devices")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_missing("sessions", json!({ "id": "laptop" })).await;

    Ok(())
}

#[laravel::test]
async fn logging_out_other_devices_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    record_session("laptop", &user).await?;

    app.delete("/settings/devices")
        .acting_as(&user)
        .form([("password", "wrong")])
        .await
        .assert_invalid(&["password"]);

    app.assert_database_has("sessions", json!({ "id": "laptop" })).await;

    Ok(())
}
