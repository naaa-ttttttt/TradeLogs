use axum::{routing::get, Router};

use super::handlers;

// routes for the users list and the edit permissions page
pub fn routes() -> Router {
    Router::new()
        .route("/settings/users", get(handlers::users_page))
        .route("/settings/users/permissions", get(handlers::permissions_page)) // no semicolon
}
