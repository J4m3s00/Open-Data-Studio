use std::path::Path;

use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{config, error::Error, models::auth::TokenResponse};

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
    pub session_id: String,
}

fn load_private_key() -> EncodingKey {
    let path = Path::new(config::CONFIG.jwt_private_key_pem_path.as_str());
    let pem = std::fs::read(path).expect("Failed to read private pem file");
    EncodingKey::from_rsa_pem(&pem).expect("Failed to parse pem file")
}

fn load_public_key() -> DecodingKey {
    let path = Path::new(config::CONFIG.jwt_public_key_pem_path.as_str());
    let pem = std::fs::read(path).expect("Failed to read public pem file");
    DecodingKey::from_rsa_pem(&pem).expect("Failed to parse public pem file")
}

pub fn generate_jwt(user_id: &Uuid, session_id: &Uuid) -> TokenResponse {
    let issuer = config::CONFIG.jwt_issuer.as_str();
    let audience = config::CONFIG.jwt_audience.as_str();
    let ttl_min = config::CONFIG.access_token_ttl_min as i64;
    let iat = Utc::now();
    let exp = iat + Duration::minutes(ttl_min);

    let claims = Claims {
        iss: issuer.to_string(),
        sub: user_id.to_string(),
        aud: audience.to_string(),
        exp: exp.timestamp(),
        iat: iat.timestamp(),
        jti: Uuid::new_v4().to_string(),
        session_id: session_id.to_string(),
    };

    let token = encode(
        &Header::new(jsonwebtoken::Algorithm::RS256),
        &claims,
        &load_private_key(),
    )
    .expect("Failed to encode JWT");

    TokenResponse {
        access_token: token,
        expires_in: exp.timestamp(),
    }
}

pub fn validate_jwt(token: &str) -> Result<Claims, Error> {
    let mut validation = Validation::new(jsonwebtoken::Algorithm::RS256);
    validation.set_issuer(&[config::CONFIG.jwt_issuer.as_str()]);
    validation.set_audience(&[config::CONFIG.jwt_audience.as_str()]);

    let token_data = decode::<Claims>(token, &load_public_key(), &validation)
        .map_err(|_| Error::Unauthorized)?;

    Ok(token_data.claims)
}
