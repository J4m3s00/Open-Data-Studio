use std::future::Future;
use std::pin::Pin;

use actix_web::{FromRequest, HttpRequest, dev::Payload, web};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::auth::Session;
use crate::error::Error;

use super::jwt::validate_jwt;

/// Authenticated user extractor that provides the user ID from a valid JWT token
/// and verifies the session is not revoked or expired in the database
pub struct AuthUser {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

impl FromRequest for AuthUser {
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, payload: &mut Payload) -> Self::Future {
        // Extract bearer token
        let bearer_auth = match BearerAuth::from_request(req, payload).into_inner() {
            Ok(auth) => auth,
            Err(_) => return Box::pin(async { Err(Error::Unauthorized) }),
        };

        let token = bearer_auth.token().to_string();

        // Get database pool from app data
        let db = match req.app_data::<web::Data<PgPool>>() {
            Some(pool) => pool.clone(),
            None => return Box::pin(async { Err(Error::Unauthorized) }),
        };

        Box::pin(async move {
            // Validate JWT token
            let claims = validate_jwt(&token)?;

            let user_id = Uuid::parse_str(&claims.sub)
                .map_err(|_| Error::Unauthorized)?;

            let session_id = Uuid::parse_str(&claims.session_id)
                .map_err(|_| Error::Unauthorized)?;

            // Query database to verify session is not revoked or expired
            let session = Session::find_by_id(db.get_ref(), session_id)
                .await?
                .ok_or(Error::Unauthorized)?;

            // Check if session is revoked
            if session.revoked {
                return Err(Error::Unauthorized);
            }

            // Check if session is expired
            if session.expires_at < Utc::now() {
                return Err(Error::Unauthorized);
            }

            Ok(AuthUser {
                user_id,
                session_id,
            })
        })
    }
}
