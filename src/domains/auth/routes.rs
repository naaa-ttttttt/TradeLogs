use axum::{routing::get, Router};

use super::handlers::{
    check_email_page, expired_page, onboarding_page, register_page, sign_in_page,
    submit_account_sign_in, submit_register, verified_page,
};

// account pages
pub fn routes() -> Router {
    Router::new()
        .route("/register", get(register_page).post(submit_register))
        .route("/verify-email", get(check_email_page))
        .route("/verify-email/confirm", get(verified_page))
        .route("/verify-email/expired", get(expired_page))
        .route("/sign-in", get(sign_in_page).post(submit_account_sign_in))
        .route("/onboarding", get(onboarding_page))
}
