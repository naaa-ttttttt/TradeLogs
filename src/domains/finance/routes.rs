use axum::{routing::get, Router};

use super::handlers;

// routes for the finance pages
pub fn routes() -> Router {
    Router::new()
        .route("/finance", get(handlers::finance_page))
        .route("/finance/expenses", get(handlers::expenses_page))
}
