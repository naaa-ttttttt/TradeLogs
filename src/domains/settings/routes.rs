use axum::{routing::get, Router};

use super::handlers::settings_page;

// settings has one page for now
pub fn routes() -> Router {
    Router::new().route("/settings", get(settings_page))
}
