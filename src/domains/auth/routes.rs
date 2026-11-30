use axum::{routing::get, Router};

use super::handlers::{onboarding_page, register_page, sign_in_page};

// the three account pages
pub fn routes() -> Router {
    Router::new()
        .route("/sign-in", get(sign_in_page))
        .route("/register", get(register_page))
        .route("/onboarding", get(onboarding_page))
}
