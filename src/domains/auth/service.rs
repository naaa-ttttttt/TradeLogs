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

fn clean_name(value: &str, label: &str) -> Result<String, RegisterError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(RegisterError::Invalid(format!("{label} is required")));
    }
    if value.chars().count() > 100 {
        return Err(RegisterError::Invalid(format!("{label} is too long")));
    }
    Ok(value.to_string())
}

fn clean_email(value: &str) -> Result<String, RegisterError> {
    let email = value.trim().to_lowercase();

    let valid = email.len() <= 250
        && !email.contains(char::is_whitespace)
        && match email.split_once('@') {
            Some((local, domain)) => {
                !local.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
                    && !domain.contains('@')
            }
            None => false,
        };

    if !valid {
        return Err(RegisterError::Invalid(
            "Enter a valid email address".to_string(),
        ));
    }
    Ok(email)
}

fn check_password(password: &str) -> Result<(), RegisterError> {
    let length = password.chars().count();
    if length < 8 {
        return Err(RegisterError::Invalid(
            "Password must be at least 8 characters".to_string(),
        ));
    }
    if length > 128 {
        return Err(RegisterError::Invalid(
            "Password must be at most 128 characters".to_string(),
        ));
    }
    Ok(())
}

async fn hash_password(password: String) -> Result<String, RegisterError> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|_| RegisterError::Internal)
    })
    .await
    .map_err(|_| RegisterError::Internal)?
}
