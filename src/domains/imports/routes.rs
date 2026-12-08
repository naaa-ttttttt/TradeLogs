use axum::{routing::get, Router};

use super::handlers;

// routes for the imports pages
pub fn routes() -> Router {
    Router::new().route("/imports", get(handlers::imports_page))
}
