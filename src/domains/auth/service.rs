use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::{model::User, repo};

#[derive(Debug, Error)]
pub enum RegisterError {
    #[error("{0}")]
    Invalid(String),
    #[error("An account with this email already exists")]
    EmailTaken,
    #[error("Something went wrong, please try again")]
    Internal,
}
