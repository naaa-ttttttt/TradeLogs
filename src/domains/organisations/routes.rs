use axum::{routing::get, Router};

use super::handlers::{
    change_passcode_page, create_passcode_page, forgot_passcode_page, list_page, new_page,
    reset_passcode_page, sign_in_page, submit_first_passcode, submit_new_organisation,
    submit_new_passcode, submit_passcode_change, submit_sign_in,
};

// organisation list, creation, sign-in and passcode pages
pub fn routes() -> Router {
    Router::new()
        .route("/organisations", get(list_page))
        .route("/organisations/new", get(new_page).post(submit_new_organisation))
        .route("/organisations/:slug/sign-in", get(sign_in_page).post(submit_sign_in))
        .route("/organisations/:slug/passcode/create", get(create_passcode_page).post(submit_first_passcode))
        .route("/organisations/:slug/passcode/forgot", get(forgot_passcode_page))
        .route("/organisations/:slug/passcode/reset", get(reset_passcode_page).post(submit_new_passcode))
        .route("/organisations/:slug/passcode/change", get(change_passcode_page).post(submit_passcode_change))
}
