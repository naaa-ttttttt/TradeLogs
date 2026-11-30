use axum::{routing::get, Router};

use super::handlers;

// route for the audit log
pub fn routes() -> Router {
    Router::new().route("/audit-log", get(handlers::audit_page)) // no semicolon
}
