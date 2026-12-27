use axum::{extract::State, response::Redirect};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use time::Duration;

use super::tokens;
use crate::state::AppState;

pub const STATE_COOKIE: &str = "tradelogs_google_state";

pub async fn start_google_sign_in(
    State(state): State<AppState>,
    jar: CookieJar,
) -> (CookieJar, Redirect) {
    // 1. make a random value
    let random_state = tokens::generate_token();

    // 2. keep a copy in the browser for 10 minutes
    let cookie = Cookie::build((STATE_COOKIE, random_state.clone()))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(state.app_url.starts_with("https://"))
        .max_age(Duration::minutes(10))
        .build();

    // 3. send the browser to Google
    let redirect_uri = format!("{}/auth/google/callback", state.app_url);
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&state={}",
        urlencoding::encode(&state.google_client_id),
        urlencoding::encode(&redirect_uri),
        random_state,
    );

    (jar.add(cookie), Redirect::to(&url))
}
