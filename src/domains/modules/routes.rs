use axum::{routing::get, Router};

use super::handlers;

// routes for the modules page
pub fn routes() -> Router {
    Router::new().route("/settings/modules", get(handlers::modules_page)) // no semicolon
}
