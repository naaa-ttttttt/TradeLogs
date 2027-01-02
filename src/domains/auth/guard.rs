use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;

use super::{service, session};
use crate::state::AppState;
use super::current_user::CURRENT_USER;

pub async fn require_sign_in(
    State(state): State<AppState>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Response {
    // no session cookie: go to sign-in
    let Some(cookie) = jar.get(session::COOKIE_NAME) else {
        return Redirect::to("/sign-in").into_response();
    };

        // ask the database if the session is still alive
    let user = match service::user_from_session(&state.db, cookie.value()).await {
        Ok(Some(user)) => user,
        Ok(None) => return Redirect::to("/sign-in").into_response(),
        Err(err) => {
            eprintln!("require_sign_in failed: {err}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong, please try again",
            )
                .into_response();
        }
    };

    request.extensions_mut().insert(user.clone());

    // run the page with the user set, then tell the browser not to store it
    let mut response = CURRENT_USER.scope(user, next.run(request)).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
