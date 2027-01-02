use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::model::{AuthToken, User};

pub async fn insert_user(
    pool: &PgPool,
    user_id: Uuid,
    first_name: &str,
    last_name: &str,
    email: &str,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (user_id, first_name, last_name, email, password_hash)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING *",
    )
    .bind(user_id)
    .bind(first_name)
    .bind(last_name)
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}

pub async fn find_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
}


pub async fn insert_token(
    pool: &PgPool,
    token_id: Uuid,
    user_id: Uuid,
    purpose: &str,
    token_hash: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO auth_tokens (token_id, user_id, purpose, token_hash, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(token_id)
    .bind(user_id)
    .bind(purpose)
    .bind(token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn consume_token(
    pool: &PgPool,
    token_hash: &str,
    purpose: &str,
) -> Result<Option<AuthToken>, sqlx::Error> {
    sqlx::query_as::<_, AuthToken>(
        "UPDATE auth_tokens
         SET used_at = NOW()
         WHERE token_hash = $1
           AND purpose = $2
           AND used_at IS NULL
           AND expires_at > NOW()
         RETURNING *",
    )
    .bind(token_hash)
    .bind(purpose)
    .fetch_optional(pool)
    .await
}

pub async fn invalidate_user_tokens(
    pool: &PgPool,
    user_id: Uuid,
    purpose: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE auth_tokens
         SET used_at = NOW()
         WHERE user_id = $1 AND purpose = $2 AND used_at IS NULL",
    )
    .bind(user_id)
    .bind(purpose)
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn mark_email_verified(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE users
         SET email_verified_at = NOW(), updated_at = NOW()
         WHERE user_id = $1 AND email_verified_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn insert_session(
    pool: &PgPool,
    session_id: Uuid,
    user_id: Uuid,
    token_hash: &str,
    remember: bool,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sessions (session_id, user_id, token_hash, remember, expires_at)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(session_id)
    .bind(user_id)
    .bind(token_hash)
    .bind(remember)
    .bind(expires_at)
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn find_user_by_session(
    pool: &PgPool,
    token_hash: &str,
    idle_minutes: i32,
    remember_idle_minutes: i32,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "UPDATE sessions s
         SET last_seen_at = NOW()
         FROM users u
         WHERE s.token_hash = $1
           AND s.user_id = u.user_id
           AND s.expires_at > NOW()
           AND s.last_seen_at > NOW() - make_interval(
                 mins => CASE WHEN s.remember THEN $3::int ELSE $2::int END)
         RETURNING u.*",
    )
    .bind(token_hash)
    .bind(idle_minutes)
    .bind(remember_idle_minutes)
    .fetch_optional(pool)
    .await
}

pub async fn delete_session(pool: &PgPool, token_hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
        .bind(token_hash)
        .execute(pool)
        .await?;

    Ok(())
}


pub async fn find_user_by_google_id(
    pool: &PgPool,
    google_id: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE google_id = $1")
        .bind(google_id)
        .fetch_optional(pool)
        .await
}

pub async fn link_google_account(
    pool: &PgPool,
    user_id: Uuid,
    google_id: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "UPDATE users
         SET google_id = $2,
             password_hash = CASE WHEN email_verified_at IS NULL THEN NULL ELSE password_hash END,
             email_verified_at = COALESCE(email_verified_at, NOW()),
             updated_at = NOW()
         WHERE user_id = $1 AND google_id IS NULL
         RETURNING *",
    )
    .bind(user_id)
    .bind(google_id)
    .fetch_optional(pool)
    .await
}

pub async fn insert_google_user(
    pool: &PgPool,
    user_id: Uuid,
    first_name: &str,
    last_name: &str,
    email: &str,
    google_id: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (user_id, first_name, last_name, email, google_id, email_verified_at)
         VALUES ($1, $2, $3, $4, $5, NOW())
         RETURNING *",
    )
    .bind(user_id)
    .bind(first_name)
    .bind(last_name)
    .bind(email)
    .bind(google_id)
    .fetch_one(pool)
    .await
}

pub async fn update_password(
    pool: &PgPool,
    user_id: Uuid,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "UPDATE users
         SET password_hash = $2,
         failed_logins = 0, locked_until = NULL,
             email_verified_at = COALESCE(email_verified_at, NOW()),
             updated_at = NOW()
         WHERE user_id = $1
         RETURNING *",
    )
    .bind(user_id)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}

pub async fn delete_user_sessions(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(())
}


// returns true when this failure locks the account
pub async fn record_failed_login(
    pool: &PgPool,
    user_id: Uuid,
    max_tries: i32,
    lock_minutes: i32,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "UPDATE users
         SET failed_logins = CASE WHEN failed_logins + 1 >= $2 THEN 0
                                  ELSE failed_logins + 1 END,
             locked_until = CASE WHEN failed_logins + 1 >= $2
                                 THEN NOW() + make_interval(mins => $3)
                                 ELSE locked_until END
         WHERE user_id = $1
         RETURNING COALESCE(locked_until > NOW(), false)",
    )
    .bind(user_id)
    .bind(max_tries)
    .bind(lock_minutes)
    .fetch_one(pool)
    .await
}

pub async fn clear_failed_logins(pool: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET failed_logins = 0, locked_until = NULL WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;

    Ok(())
}


pub async fn update_profile(
    pool: &PgPool,
    user_id: Uuid,
    first_name: &str,
    last_name: &str,
    phone_number: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE users
         SET first_name = $2, last_name = $3, phone_number = $4, updated_at = NOW()
         WHERE user_id = $1",
    )
    .bind(user_id)
    .bind(first_name)
    .bind(last_name)
    .bind(phone_number)
    .execute(pool)
    .await?;

    Ok(())
}


pub async fn has_recent_token(
    pool: &PgPool,
    user_id: Uuid,
    purpose: &str,
    minutes: i32,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM auth_tokens
         WHERE user_id = $1 AND purpose = $2
           AND created_at > NOW() - make_interval(mins => $3))",
    )
    .bind(user_id)
    .bind(purpose)
    .bind(minutes)
    .fetch_one(pool)
    .await
}
