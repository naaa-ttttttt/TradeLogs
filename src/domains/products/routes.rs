use axum::{routing::get, Router};

use super::handlers;

// routes for the products and services pages
pub fn routes() -> Router {
    Router::new()
        .route("/products", get(handlers::catalogue_page))
        .route("/products/new", get(handlers::new_item_page)) // no semicolon
}
