use axum::{routing::get, Router};

use super::handlers;

// routes for the payroll pages
pub fn routes() -> Router {
    Router::new()
        .route("/payroll", get(handlers::payroll_page))
        .route("/payroll/run", get(handlers::run_page))
}
