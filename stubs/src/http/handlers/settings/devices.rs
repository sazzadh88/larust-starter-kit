use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

#[derive(db::FromRow)]
struct SessionRow {
    id: String,
    ip_address: Option<String>,
    user_agent: Option<String>,
    last_activity: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Device {
    ip_address: Option<String>,
    user_agent: Option<String>,
    last_active: String,
    is_current: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct LogoutOtherDevices {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let current = session.id();
    let user_id = user.id;

    let devices: Vec<Device> = db::query!(
        "SELECT id, ip_address, user_agent, last_activity FROM sessions
         WHERE user_id = {user_id} ORDER BY last_activity DESC"
    )
    .select_as::<SessionRow>()
    .await?
    .into_iter()
    .map(|row| Device {
        is_current: row.id == current,
        ip_address: row.ip_address,
        user_agent: row.user_agent,
        last_active: row.last_activity.for_humans(),
    })
    .collect();

    Ok(inertia::render("settings/Devices", props! { devices }))
}

pub async fn destroy(
    user: Authenticated<User>,
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<LogoutOtherDevices>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    let current = session.id();
    let user_id = user.id;

    db::query!("DELETE FROM sessions WHERE user_id = {user_id} AND id != {current}")
        .delete()
        .await?;

    Ok(Redirect::back().with("status", "You're logged out on your other devices."))
}
