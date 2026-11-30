use axum::{routing::get, Router};

use super::handlers;

// route for the approvals inbox
pub fn routes() -> Router {
    Router::new().route("/approvals", get(handlers::approvals_page)) // no semicolon
}
