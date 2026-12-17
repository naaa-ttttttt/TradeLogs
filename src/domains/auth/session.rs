use axum_extra::extract::cookie::{Cookie, SameSite};
use time::Duration;

pub const COOKIE_NAME: &str = "tradelogs_session";

// idle logout: 30 minutes, or 30 days when "remember this device" is ticked
pub const IDLE_MINUTES: i32 = 30;
pub const REMEMBER_IDLE_MINUTES: i32 = 60 * 24 * 30;

// hard limit: the session ends then, even if the person is active
pub const SESSION_HOURS: i64 = 24;
pub const REMEMBER_DAYS: i64 = 30;

pub fn session_cookie(token: String, remember: bool, secure: bool) -> Cookie<'static> {
    let mut builder = Cookie::build((COOKIE_NAME, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(secure);

    if remember {
        builder = builder.max_age(Duration::days(REMEMBER_DAYS));
    }

    builder.build()
}

pub fn removal_cookie() -> Cookie<'static> {
    Cookie::build(COOKIE_NAME).path("/").build()
}
