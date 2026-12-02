// src/domains/staff/routes.rs
use axum::{routing::get, Router};

use super::handlers;

// routes for the staff pages
pub fn routes() -> Router {
    Router::new()
        .route("/staff", get(handlers::staff_page))
        .route("/staff/new", get(handlers::new_staff_page))
        .route("/staff/profile", get(handlers::profile_page))
        .route("/staff/roles", get(handlers::roles_page)) // no semicolon
}
