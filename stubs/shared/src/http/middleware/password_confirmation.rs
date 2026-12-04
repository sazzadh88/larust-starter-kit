use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::http::handlers::auth::password_confirmation;

pub const CONFIRMED_AT: &str = "auth.password_confirmed_at";

#[middleware]
pub async fn require_password_confirmation(session: Session, request: Request, next: Next) -> Response {
    let confirmed_at: Option<Timestamp> = session.get(CONFIRMED_AT);

    if confirmed_at.is_some_and(|at| at.plus(3.hours()).is_future()) {
        return next.run(request).await;
    }

    session.put("url.intended", request.full_url());

    redirect!(password_confirmation::create).into_response()
}
