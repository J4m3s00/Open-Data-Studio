use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::{generate_refresh_token, hash_refresh_token, jwt::generate_jwt},
    error::Result,
    models::auth::TokenResponse,
};

pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub device_info: Option<String>,
    pub ip_address: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_used_at: chrono::DateTime<chrono::Utc>,
    pub current_refresh_token_hash: Option<String>,
    pub token_family_id: Uuid,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub revoked: bool,
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub struct TokenHistory {
    pub id: Uuid,
    pub session_id: Uuid,
    pub token_hash: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub replaced_by: Option<Uuid>,
    pub used: bool,
    pub used_at: Option<chrono::DateTime<chrono::Utc>>,
}

pub async fn create_session_and_issue_tokens(
    db: &PgPool,
    user_id: Uuid,
    device_info: Option<String>,
) -> Result<(TokenResponse, String)> {
    let refresh_token = generate_refresh_token();
    let refresh_hash = hash_refresh_token(&refresh_token);

    let rec = sqlx::query!("INSERT INTO sessions (user_id, current_refresh_token_hash, device_info, ip_address, expires_at) VALUES ($1, $2, $3, NULL, NOW() + INTERVAL '30 days') RETURNING id, token_family_id", user_id, refresh_hash, device_info)
        .fetch_one(db).await?;
    let session_id: uuid::Uuid = rec.id;

    sqlx::query!(
        "INSERT INTO refresh_token_history (session_id, token_hash) VALUES ($1, $2)",
        session_id,
        refresh_hash
    )
    .execute(db)
    .await?;

    let jwt = generate_jwt(&user_id, &session_id);

    Ok((jwt, refresh_token))
}

impl Session {
    pub async fn find_by_id(db: &PgPool, session_id: Uuid) -> Result<Option<Session>> {
        let session = sqlx::query_as!(
            Session,
            r#"
        SELECT id, user_id, device_info, ip_address, created_at, last_used_at, 
               current_refresh_token_hash, token_family_id, expires_at, revoked, revoked_at
        FROM sessions
        WHERE id = $1 
        "#,
            session_id
        )
        .fetch_optional(db)
        .await?;

        Ok(session)
    }

    pub async fn find_by_refresh_token_hash(
        db: &PgPool,
        refresh_token_hash: &str,
    ) -> Result<Option<Session>> {
        let session = sqlx::query_as!(
            Session,
            r#"
        SELECT id, user_id, device_info, ip_address, created_at, last_used_at, 
               current_refresh_token_hash, token_family_id, expires_at, revoked, revoked_at
        FROM sessions
        WHERE current_refresh_token_hash = $1 
        "#,
            refresh_token_hash
        )
        .fetch_optional(db)
        .await?;

        Ok(session)
    }

    pub async fn revoke(&self, db: &PgPool) -> Result<()> {
        sqlx::query!(
            "UPDATE sessions SET revoked = TRUE, revoked_at = NOW() WHERE id = $1",
            self.id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn append_to_history(&self, db: &PgPool, new_token_hash: &str) -> Result<()> {
        sqlx::query!(
            "INSERT INTO refresh_token_history (session_id, token_hash) VALUES ($1, $2)",
            self.id,
            new_token_hash
        )
        .execute(db)
        .await?;

        // Update current refresh token hash in sessions table
        sqlx::query!(
            "UPDATE sessions SET current_refresh_token_hash = $1, last_used_at = NOW() WHERE id = $2",
            new_token_hash,
            self.id
        )
        .execute(db)
        .await?;

        Ok(())
    }

    pub async fn revoke_family(db: &PgPool, token_family_id: &Uuid) -> Result<()> {
        sqlx::query!(
            "UPDATE sessions SET revoked = TRUE, revoked_at = NOW() WHERE token_family_id = $1",
            token_family_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// Delete expired or revoked sessions (cleanup job)
    pub async fn cleanup_expired_sessions(db: &PgPool) -> Result<u64> {
        let result = sqlx::query!(
            r#"
            DELETE FROM sessions
            WHERE expires_at < NOW() OR revoked = TRUE
            "#
        )
        .execute(db)
        .await?;

        Ok(result.rows_affected())
    }

    /// Delete old refresh token history entries for deleted sessions
    pub async fn cleanup_orphaned_token_history(db: &PgPool) -> Result<u64> {
        let result = sqlx::query!(
            r#"
            DELETE FROM refresh_token_history
            WHERE session_id NOT IN (SELECT id FROM sessions)
            "#
        )
        .execute(db)
        .await?;

        Ok(result.rows_affected())
    }
}

impl TokenHistory {
    pub async fn find_by_token_hash(db: &PgPool, token_hash: &str) -> Result<Option<TokenHistory>> {
        let token_history = sqlx::query_as!(
            TokenHistory,
            r#"
        SELECT id, session_id, token_hash, created_at, replaced_by, used, used_at
        FROM refresh_token_history
        WHERE token_hash = $1
        "#,
            token_hash
        )
        .fetch_optional(db)
        .await?;

        Ok(token_history)
    }

    pub async fn set_used(&self, db: &PgPool) -> Result<()> {
        sqlx::query!(
            "UPDATE refresh_token_history SET used = TRUE, used_at = NOW() WHERE id = $1",
            self.id
        )
        .execute(db)
        .await?;

        Ok(())
    }
}
