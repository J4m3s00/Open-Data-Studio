use actix_web::cookie::{Cookie, SameSite};
use argon2::{
    Argon2, PasswordHash, PasswordVerifier,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use base64::{Engine, engine::general_purpose};
use hex::encode as hex_encode;
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::{config, error::Result};

pub mod extractor;
pub mod jwt;
pub mod rate_limit;

pub type HashedPassword = String;

pub fn generate_refresh_token() -> String {
    let mut buf = [0u8; 64];
    rand::rng().fill_bytes(&mut buf);
    general_purpose::URL_SAFE_NO_PAD.encode(&buf)
}

pub fn hash_refresh_token(token: &str) -> String {
    let secret = config::CONFIG.refresh_token_hash_secret.as_bytes();
    let mut hasher = Sha256::new();
    hasher.update(secret);
    hasher.update(token.as_bytes());
    hex_encode(hasher.finalize())
}

pub fn hash_password(password: &str) -> HashedPassword {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .expect("Failed to generate password hash")
        .to_string();

    password_hash
}

pub fn verify_password(password: &str, password_hash: &HashedPassword) -> Result<()> {
    let parsed_hash = PasswordHash::new(&password_hash)?;
    Argon2::default().verify_password(password.as_bytes(), &parsed_hash)?;
    Ok(())
}

/// Creates a refresh token cookie with appropriate security settings
///
/// Security flags:
/// - `HttpOnly`: Prevents JavaScript access (XSS protection)
/// - `Secure`: Only sent over HTTPS in production (allows HTTP in development)
/// - `SameSite::Lax`: CSRF protection, allows navigation from external sites
/// - `Path`: Scoped to root
pub fn create_refresh_token_cookie(refresh_token: String) -> Cookie<'static> {
    let is_production = config::CONFIG.environment.is_production();

    Cookie::build("refresh_token", refresh_token)
        .http_only(true)
        .secure(is_production)
        .same_site(SameSite::Lax)
        .path("/")
        .finish()
}
