use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use time::Duration;

use super::{handlers::SignInPage, service, session, tokens};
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

#[derive(Deserialize)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
pub struct GoogleUser {
    pub sub: String, // the permanent Google ID
    pub email: String,
    pub email_verified: bool,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub hd: Option<String>, // set for Google work accounts
}

async fn fetch_google_user(state: &AppState, code: &str) -> Result<GoogleUser, reqwest::Error> {
    // give up if Google takes more than 10 seconds
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    let redirect_uri = format!("{}/auth/google/callback", state.app_url);

    // swap the code for an access token
    let token: TokenResponse = client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code),
            ("client_id", state.google_client_id.as_str()),
            ("client_secret", state.google_client_secret.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    // ask Google who this is
    client
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&token.access_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

pub async fn finish_google_sign_in(
    jar: CookieJar,
    Query(query): Query<CallbackQuery>,
    State(state): State<AppState>,
) -> (CookieJar, Response) {
    // read our copy of state, then throw the cookie away
    let expected = jar.get(STATE_COOKIE).map(|c| c.value().to_string());
    let jar = jar.remove(Cookie::build(STATE_COOKIE).path("/").build());

    if query.error.is_some() {
        return (jar, Redirect::to("/sign-in").into_response());
    }

    if expected.is_none() || query.state != expected {
        eprintln!("google sign-in: state did not match");
        return (jar, Redirect::to("/sign-in").into_response());
    }

    let Some(code) = query.code else {
        return (jar, Redirect::to("/sign-in").into_response());
    };

        let failed = SignInPage {
        error: Some("Google sign-in failed, please try again".to_string()),
    };

    let google_user = match fetch_google_user(&state, &code).await {
        Ok(user) => user,
        Err(err) => {
            eprintln!("google sign-in failed: {err}");
            return (jar, failed.into_response());
        }
    };

    match service::sign_in_google_user(&state.db, google_user).await {
        Ok(token) => {
            let secure = state.app_url.starts_with("https://");
            let jar = jar.add(session::session_cookie(token, false, secure));
            (jar, Redirect::to("/organisations").into_response())
        }
        Err(err) => {
            eprintln!("google sign-in refused: {err}");
            (jar, failed.into_response())
        }
    }
}
