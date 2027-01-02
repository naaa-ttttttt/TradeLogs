use axum::{
    routing::{get, post},
    Router,
};

use super::google::{finish_google_sign_in, start_google_sign_in};
use super::handlers::{
    change_password_page, check_email_page, confirm_email, forgot_password_page,
    onboarding_page, profile_page, register_page, reset_password_page, sign_in_page,
    sign_out, submit_account_sign_in, submit_change_password, submit_forgot_password,
    submit_profile, submit_register, submit_resend, submit_reset_password,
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
        .route("/forgot-password", get(forgot_password_page).post(submit_forgot_password))
        .route("/reset-password", get(reset_password_page).post(submit_reset_password))
        .with_state(state)
}

// private: main.rs puts the sign-in guard in front of this
pub fn profile_routes(state: AppState) -> Router {
    Router::new()
        .route("/profile", get(profile_page).post(submit_profile))
        .route("/profile/password", get(change_password_page).post(submit_change_password))
        .with_state(state)
}
