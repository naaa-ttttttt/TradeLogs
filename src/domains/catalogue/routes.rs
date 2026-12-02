// src/domains/catalogue/routes.rs
use axum::{Router, routing::get};

use super::handlers;

pub fn routes() -> Router {
    Router::new()
        .route("/products", get(handlers::index))
        .route("/products/new", get(handlers::new_item))
}
