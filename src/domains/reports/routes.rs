use axum::{routing::get, Router};

use super::handlers;

// routes for the reports pages
pub fn routes() -> Router {
    Router::new().route("/reports", get(handlers::reports_page))
}
