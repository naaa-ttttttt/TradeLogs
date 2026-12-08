use axum::{routing::get, Router};

use super::handlers;

// routes for the forms pages
pub fn routes() -> Router {
    Router::new().route("/forms", get(handlers::forms_page)).route("/forms/builder", get(handlers::builder_page)).route("/forms/submissions", get(handlers::submissions_page))
}
