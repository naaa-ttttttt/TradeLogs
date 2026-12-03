use axum::{routing::get, Router};

use super::handlers;

// routes for the sales pages
pub fn routes() -> Router {
    Router::new()
        .route("/sales/new", get(handlers::new_sale_page))
        .route("/sales/receipt", get(handlers::receipt_page))
        .route("/sales", get(handlers::history_page))
        .route("/sales/detail", get(handlers::detail_page))
}
