use axum_extra::extract::cookie::{Cookie, SameSite};
use time::Duration;

pub const COOKIE_NAME: &str = "tradelogs_session";

// idle logout: 30 minutes, or 30 days when "remember this device" is ticked
pub const IDLE_MINUTES: i32 = 30;
pub const REMEMBER_IDLE_MINUTES: i32 = 60 * 24 * 30;

// hard limit: the session ends then, even if the person is active
pub const SESSION_HOURS: i64 = 24;
pub const REMEMBER_DAYS: i64 = 30;

