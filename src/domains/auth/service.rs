use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use sqlx::PgPool;
use thiserror::Error;
use uuid::Uuid;

use super::google::GoogleUser;
use super::{model::User, repo, session, tokens};
use crate::email;
use std::sync::LazyLock;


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

pub async fn register_user(
    pool: &PgPool,
    first_name: &str,
    last_name: &str,
    email: &str,
    password: &str,
) -> Result<User, RegisterError> {
    let first_name = clean_name(first_name, "First name")?;
    let last_name = clean_name(last_name, "Last name")?;
    let email = clean_email(email)?;
    check_password(password)?;

    let password_hash = hash_password(password.to_string()).await?;
    let user_id = Uuid::new_v4();

    repo::insert_user(pool, user_id, &first_name, &last_name, &email, &password_hash)
        .await
        .map_err(|err| match &err {
            sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
                RegisterError::EmailTaken
            }
            _ => {
                eprintln!("register_user failed: {err}");
                RegisterError::Internal
            }
        })
}


pub async fn send_verification_email(
    pool: &PgPool,
    app_url: &str,
    user: &User,
) -> Result<(), sqlx::Error> {
    repo::invalidate_user_tokens(pool, user.user_id, tokens::EMAIL_VERIFICATION).await?;

    let token = tokens::generate_token();
    let token_hash = tokens::hash_token(&token);
    let expires_at = Utc::now() + Duration::hours(tokens::EMAIL_VERIFICATION_HOURS);

    repo::insert_token(
        pool,
        Uuid::new_v4(),
        user.user_id,
        tokens::EMAIL_VERIFICATION,
        &token_hash,
        expires_at,
    )
    .await?;

    let link = format!("{app_url}/verify-email/confirm?token={token}");
    let body = format!(
        "Hi {},\n\nConfirm your email address to activate your TradeLogs account:\n{}\n\nThis link expires in {} hours. If you did not create this account, you can ignore this email.",
        user.first_name,
        link,
        tokens::EMAIL_VERIFICATION_HOURS
    );

    email::send_email(&user.email, "Verify your TradeLogs email", &body).await;

    Ok(())
}

pub async fn verify_email(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
    let token_hash = tokens::hash_token(token);

    match repo::consume_token(pool, &token_hash, tokens::EMAIL_VERIFICATION).await? {
        Some(found) => {
            repo::mark_email_verified(pool, found.user_id).await?;
            Ok(true)
        }
        None => Ok(false),
    }
}


const EMAIL_COOLDOWN_MINUTES: i32 = 5;
pub async fn resend_verification(
    pool: &PgPool,
    app_url: &str,
    email: &str,
) -> Result<(), sqlx::Error> {
    let email = email.trim().to_lowercase();

    if let Some(user) = repo::find_user_by_email(pool, &email).await? {
        if user.email_verified_at.is_none()
            && !repo::has_recent_token(pool, user.user_id, tokens::EMAIL_VERIFICATION, EMAIL_COOLDOWN_MINUTES).await?
        {
            send_verification_email(pool, app_url, &user).await?;
        }
    }

    Ok(())
}

pub async fn request_password_reset(
    pool: &PgPool,
    app_url: &str,
    email: &str,
) -> Result<(), sqlx::Error> {
    let email = email.trim().to_lowercase();

    let Some(user) = repo::find_user_by_email(pool, &email).await? else {
        return Ok(());
    };

    repo::invalidate_user_tokens(pool, user.user_id, tokens::PASSWORD_RESET).await?;

    let token = tokens::generate_token();
    let token_hash = tokens::hash_token(&token);
    let expires_at = Utc::now() + Duration::minutes(tokens::PASSWORD_RESET_MINUTES);

    repo::insert_token(
        pool,
        Uuid::new_v4(),
        user.user_id,
        tokens::PASSWORD_RESET,
        &token_hash,
        expires_at,
    )
    .await?;

    let link = format!("{app_url}/reset-password?token={token}");
    let body = format!(
        "Hi {},\n\nReset your TradeLogs password:\n{}\n\nThis link expires in {} minutes. If you did not ask for this, you can ignore this email.",
        user.first_name,
        link,
        tokens::PASSWORD_RESET_MINUTES
    );

    email::send_email(&user.email, "Reset your TradeLogs password", &body).await;

    Ok(())
}

#[derive(Debug, Error)]
pub enum ResetError {
    #[error("{0}")]
    Invalid(String),
    #[error("This reset link is invalid or has expired")]
    BadLink,
    #[error("Something went wrong, please try again")]
    Internal,
}

#[derive(Debug, Error)]
pub enum LoginError {
    #[error("Incorrect email or password")]
    InvalidCredentials,
    #[error("Please verify your email before signing in")]
    EmailNotVerified,
    #[error("Something went wrong, please try again")]
    Internal,
}


static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(tokens::generate_token().as_bytes(), &salt)
        .expect("failed to build dummy hash")
        .to_string()
});

async fn verify_password(password: String, stored_hash: String) -> bool {
    tokio::task::spawn_blocking(move || match PasswordHash::new(&stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    })
    .await
    .unwrap_or(false)
}

const MAX_FAILED_LOGINS: i32 = 5;
const LOCK_MINUTES: i32 = 15;

pub async fn login_user(
    pool: &PgPool,
    email: &str,
    password: &str,
    remember: bool,
) -> Result<String, LoginError> {
    let email = email.trim().to_lowercase();

    let internal = |err: sqlx::Error| {
        eprintln!("login_user failed: {err}");
        LoginError::Internal
    };

    let user = repo::find_user_by_email(pool, &email)
        .await
        .map_err(internal)?;

    let real_hash = user.as_ref().and_then(|u| u.password_hash.clone());
    let has_hash = real_hash.is_some();
    let stored_hash = real_hash.unwrap_or_else(|| DUMMY_HASH.clone());

    let password_ok = verify_password(password.to_string(), stored_hash).await;

    let user = match user {
        Some(u) if has_hash => u,
        _ => return Err(LoginError::InvalidCredentials),
    };

    if user.locked_until.is_some_and(|until| until > Utc::now()) {
        return Err(LoginError::InvalidCredentials);
    }

    if !password_ok {
        let locked_now =
            repo::record_failed_login(pool, user.user_id, MAX_FAILED_LOGINS, LOCK_MINUTES)
                .await
                .map_err(internal)?;

        if locked_now {
            let body = format!(
                "Hi {},\n\nWe paused sign-in to your TradeLogs account for {} minutes after {} wrong password attempts.\n\nIf this was you, wait or use \"Forgot password?\".\n\nIf it wasn't you, nobody got in through these attempts. If your password is weak or you use it elsewhere, change it with \"Forgot password?\".",
                user.first_name, LOCK_MINUTES, MAX_FAILED_LOGINS
            );
            email::send_email(&user.email, "TradeLogs sign-in paused", &body).await;
        }

        return Err(LoginError::InvalidCredentials);
    }

    repo::clear_failed_logins(pool, user.user_id)
        .await
        .map_err(internal)?;

    if user.email_verified_at.is_none() {
        return Err(LoginError::EmailNotVerified);
    }

    create_session(pool, user.user_id, remember)
        .await
        .map_err(internal)
}

pub async fn user_from_session(
    pool: &PgPool,
    token: &str,
) -> Result<Option<User>, sqlx::Error> {
    let token_hash = tokens::hash_token(token);

    repo::find_user_by_session(
        pool,
        &token_hash,
        session::IDLE_MINUTES,
        session::REMEMBER_IDLE_MINUTES,
    )
    .await
}


pub async fn logout_user(pool: &PgPool, token: &str) -> Result<(), sqlx::Error> {
    repo::delete_session(pool, &tokens::hash_token(token)).await
}


async fn create_session(pool: &PgPool, user_id: Uuid, remember: bool) -> Result<String, sqlx::Error> {
    let token = tokens::generate_token();
    let expires_at = if remember {
        Utc::now() + Duration::days(session::REMEMBER_DAYS)
    } else {
        Utc::now() + Duration::hours(session::SESSION_HOURS)
    };

    repo::insert_session(pool, Uuid::new_v4(), user_id, &tokens::hash_token(&token), remember, expires_at)
        .await?;

    Ok(token)
}

async fn find_or_create_google_user(pool: &PgPool, google: &GoogleUser) -> Result<Option<User>, sqlx::Error> {
    if let Some(user) = repo::find_user_by_google_id(pool, &google.sub).await? {
        return Ok(Some(user));
    }

    let email = google.email.trim().to_lowercase();

    if let Some(user) = repo::find_user_by_email(pool, &email).await? {
        if !(email.ends_with("@gmail.com") || google.hd.is_some()) {
            return Ok(None);
        }
        return repo::link_google_account(pool, user.user_id, &google.sub).await;
    }

    let first_name = google.given_name.as_deref().unwrap_or("Google user");
    let last_name = google.family_name.as_deref().unwrap_or("");

    repo::insert_google_user(pool, Uuid::new_v4(), first_name, last_name, &email, &google.sub)
        .await
        .map(Some)
}

pub async fn sign_in_google_user(pool: &PgPool, google: GoogleUser) -> Result<String, LoginError> {
    if !google.email_verified {
        return Err(LoginError::EmailNotVerified);
    }

    let user = find_or_create_google_user(pool, &google)
        .await
        .map_err(|err| {
            eprintln!("google user lookup failed: {err}");
            LoginError::Internal
        })?
        .ok_or(LoginError::InvalidCredentials)?;

    create_session(pool, user.user_id, false).await.map_err(|err| {
        eprintln!("google create_session failed: {err}");
        LoginError::Internal
    })
}

pub async fn reset_password(
    pool: &PgPool,
    token: &str,
    password: &str,
) -> Result<(), ResetError> {
    check_password(password).map_err(|err| ResetError::Invalid(err.to_string()))?;

    let password_hash = hash_password(password.to_string())
        .await
        .map_err(|_| ResetError::Internal)?;

    let internal = |err: sqlx::Error| {
        eprintln!("reset_password failed: {err}");
        ResetError::Internal
    };

    let found = repo::consume_token(pool, &tokens::hash_token(token), tokens::PASSWORD_RESET)
        .await
        .map_err(internal)?
        .ok_or(ResetError::BadLink)?;

    let user = repo::update_password(pool, found.user_id, &password_hash)
        .await
        .map_err(internal)?;
    repo::invalidate_user_tokens(pool, found.user_id, tokens::PASSWORD_RESET)
        .await
        .map_err(internal)?;
    repo::delete_user_sessions(pool, found.user_id)
        .await
        .map_err(internal)?;

    let body = format!(
    "Hi {},\n\nYour TradeLogs password was just changed.\n\nIf this was not you, use \"Forgot password?\" on the sign-in page to set a new one.",
    user.first_name
    );

    email::send_email(&user.email, "Your TradeLogs password was changed", &body).await;

    Ok(())
}

// None means no number was given
fn normalise_phone(input: &str) -> Result<Option<String>, &'static str> {
    let phone: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();

    if phone.is_empty() {
        return Ok(None);
    }

    let digits = phone.strip_prefix('+').unwrap_or(&phone);

    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err("The phone number can only contain digits");
    }

    if digits.len() < 7 || digits.len() > 15 {
        return Err("The phone number must have 7 to 15 digits");
    }

    Ok(Some(phone))
}


#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("{0}")]
    Invalid(String),
    #[error("Something went wrong, please try again")]
    Internal,
}

pub async fn update_user_profile(
    pool: &PgPool,
    user_id: Uuid,
    first_name: &str,
    last_name: &str,
    phone_number: &str,
) -> Result<(), ProfileError> {
    let first_name = clean_name(first_name, "First name")
        .map_err(|err| ProfileError::Invalid(err.to_string()))?;
    let last_name = clean_name(last_name, "Last name")
        .map_err(|err| ProfileError::Invalid(err.to_string()))?;
    let phone_number = normalise_phone(phone_number)
        .map_err(|msg| ProfileError::Invalid(msg.to_string()))?;

    repo::update_profile(pool, user_id, &first_name, &last_name, phone_number.as_deref())
        .await
        .map_err(|err| {
            eprintln!("update_user_profile failed: {err}");
            ProfileError::Internal
        })
}

#[derive(Debug, Error)]
pub enum ChangePasswordError {
    #[error("{0}")]
    Invalid(String),
    #[error("Your current password is incorrect")]
    WrongPassword,
    #[error("You have no password yet. Sign out and use \"Forgot password?\"")]
    NoPassword,
    #[error("Too many wrong attempts, try again later")]
    Locked,
    #[error("Something went wrong, please try again")]
    Internal,
}

// returns a new session token for this device
pub async fn change_password(
    pool: &PgPool,
    user: &User,
    current: &str,
    new: &str,
) -> Result<String, ChangePasswordError> {
    let internal = |err: sqlx::Error| {
        eprintln!("change_password failed: {err}");
        ChangePasswordError::Internal
    };

    let Some(stored_hash) = user.password_hash.clone() else {
        return Err(ChangePasswordError::NoPassword);
    };
    if user.locked_until.is_some_and(|until| until > Utc::now()) {
        return Err(ChangePasswordError::Locked);
    }
    check_password(new).map_err(|err| ChangePasswordError::Invalid(err.to_string()))?;

    if !verify_password(current.to_string(), stored_hash).await {
        repo::record_failed_login(pool, user.user_id, MAX_FAILED_LOGINS, LOCK_MINUTES)
            .await
            .map_err(internal)?;
        return Err(ChangePasswordError::WrongPassword);
    }

    let password_hash = hash_password(new.to_string())
        .await
        .map_err(|_| ChangePasswordError::Internal)?;

    repo::update_password(pool, user.user_id, &password_hash).await.map_err(internal)?;
    repo::invalidate_user_tokens(pool, user.user_id, tokens::PASSWORD_RESET).await.map_err(internal)?;
    repo::delete_user_sessions(pool, user.user_id).await.map_err(internal)?;

    let body = format!(
        "Hi {},\n\nYour TradeLogs password was just changed.\n\nIf this was not you, use \"Forgot password?\" on the sign-in page.",
        user.first_name
    );
    email::send_email(&user.email, "Your TradeLogs password was changed", &body).await;

    create_session(pool, user.user_id, false).await.map_err(internal)
}
