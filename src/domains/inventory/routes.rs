use axum::{routing::get, Router};

use super::handlers;

// routes for the inventory pages
pub fn routes() -> Router {
    Router::new()
        .route("/inventory", get(handlers::stock_page))
        .route("/inventory/movements", get(handlers::movements_page))
        .route("/inventory/adjust", get(handlers::adjust_page))
}
