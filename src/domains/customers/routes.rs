use axum::{routing::get, Router};

use super::handlers;

// routes for the customers pages
pub fn routes() -> Router {
    Router::new()
        .route("/customers", get(handlers::customers_page))
        .route("/customers/new", get(handlers::new_customer_page))
        .route("/customers/profile", get(handlers::profile_page))
        .route("/customers/fields", get(handlers::fields_page))
        .route("/customers/debts", get(handlers::debts_page)) // no semicolon
}
