use axum::{
    routing::{get, post},
    Router,
};

use super::google::{finish_google_sign_in, start_google_sign_in};
use super::handlers::{
    check_email_page, confirm_email, onboarding_page, register_page, sign_in_page, sign_out,
    submit_account_sign_in, submit_register, submit_resend,
};
use crate::state::AppState;

// account pages
pub fn routes(state: AppState) -> Router {
    Router::new()
        .route("/register", get(register_page).post(submit_register))
        .route("/verify-email", get(check_email_page))
        .route("/verify-email/resend", post(submit_resend))
        .route("/verify-email/confirm", get(confirm_email))
        .route("/sign-in", get(sign_in_page).post(submit_account_sign_in))
        .route("/sign-out", post(sign_out))
        .route("/onboarding", get(onboarding_page))
        .route("/auth/google", get(start_google_sign_in))
        .route("/auth/google/callback", get(finish_google_sign_in))
        .with_state(state)
}
