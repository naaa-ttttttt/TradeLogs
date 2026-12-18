use axum::{async_trait, extract::FromRequestParts, http::request::Parts, response::Redirect};
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;

use super::{service, session};
use crate::state::AppState;


pub struct AuthUser {
    pub user_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
}

impl AuthUser {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn initials(&self) -> String {
        let mut initials = String::new();
        if let Some(c) = self.first_name.chars().next() {
            initials.extend(c.to_uppercase());
        }
        if let Some(c) = self.last_name.chars().next() {
            initials.extend(c.to_uppercase());
        }
        initials
    }
}


#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = Redirect;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);

        let token = match jar.get(session::COOKIE_NAME) {
            Some(cookie) => cookie.value().to_string(),
            None => return Err(Redirect::to("/sign-in")),
        };

        match service::user_from_session(&state.db, &token).await {
            Ok(Some(user)) => Ok(AuthUser {
                user_id: user.user_id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
            }),
            Ok(None) => Err(Redirect::to("/sign-in")),
            Err(err) => {
                eprintln!("user_from_session failed: {err}");
                Err(Redirect::to("/sign-in"))
            }
        }
    }
}


#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = Redirect;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);

        let token = match jar.get(session::COOKIE_NAME) {
            Some(cookie) => cookie.value().to_string(),
            None => return Err(Redirect::to("/sign-in")),
        };

        match service::user_from_session(&state.db, &token).await {
            Ok(Some(user)) => Ok(AuthUser {
                user_id: user.user_id,
                first_name: user.first_name,
                last_name: user.last_name,
                email: user.email,
            }),
            Ok(None) => Err(Redirect::to("/sign-in")),
            Err(err) => {
                eprintln!("user_from_session failed: {err}");
                Err(Redirect::to("/sign-in"))
            }
        }
    }
}
