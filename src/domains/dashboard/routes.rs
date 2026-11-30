use axum::{routing::get, Router};

use super::handlers::dashboard_page;

// the dashboard has one page for now
pub fn routes() -> Router {
    Router::new().route("/dashboard", get(dashboard_page))
}
