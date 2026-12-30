use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};

pub const EMAIL_VERIFICATION: &str = "email_verification";
pub const EMAIL_VERIFICATION_HOURS: i64 = 24;
pub const PASSWORD_RESET: &str = "password_reset";
pub const PASSWORD_RESET_MINUTES: i64 = 30;

pub fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
