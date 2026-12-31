use axum::{
    extract::{Request, State},
    http::{header, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::state::AppState;

// rejects changing requests that did not come from our own site
pub async fn check_origin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let method = request.method();
    let only_reads = method == Method::GET || method == Method::HEAD || method == Method::OPTIONS;

    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());

    let ours = origin == Some(state.app_url.trim_end_matches('/'));

    if only_reads || ours {
        next.run(request).await
    } else {
        StatusCode::FORBIDDEN.into_response()
    }
}
