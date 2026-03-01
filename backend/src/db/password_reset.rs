use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::Result;

pub struct PasswordResetToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub used: bool,
    pub used_at: Option<DateTime<Utc>>,
}

impl PasswordResetToken {
    /// Create a new password reset token (expires in 1 hour)
    pub async fn create(db: &PgPool, user_id: Uuid, token_hash: &str) -> Result<Self> {
        let expires_at = Utc::now() + Duration::hours(1);

        let token = sqlx::query_as!(
            PasswordResetToken,
            r#"
            INSERT INTO password_reset_tokens (user_id, token_hash, expires_at)
            VALUES ($1, $2, $3)
            RETURNING id, user_id, token_hash, created_at, expires_at, used, used_at
            "#,
            user_id,
            token_hash,
            expires_at
        )
        .fetch_one(db)
        .await?;

        Ok(token)
    }

    /// Find a token by its hash
    pub async fn find_by_hash(db: &PgPool, token_hash: &str) -> Result<Option<Self>> {
        let token = sqlx::query_as!(
            PasswordResetToken,
            r#"
            SELECT id, user_id, token_hash, created_at, expires_at, used, used_at
            FROM password_reset_tokens
            WHERE token_hash = $1
            "#,
            token_hash
        )
        .fetch_optional(db)
        .await?;

        Ok(token)
    }

    /// Check if token is valid (not expired and not used)
    pub fn is_valid(&self) -> bool {
        !self.used && self.expires_at > Utc::now()
    }

    /// Mark token as used
    pub async fn mark_as_used(&self, db: &PgPool) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE password_reset_tokens
            SET used = TRUE, used_at = NOW()
            WHERE id = $1
            "#,
            self.id
        )
        .execute(db)
        .await?;

        Ok(())
    }

    /// Delete all expired and used tokens for a user (cleanup)
    pub async fn cleanup_old_tokens(db: &PgPool, user_id: Uuid) -> Result<()> {
        sqlx::query!(
            r#"
            DELETE FROM password_reset_tokens
            WHERE user_id = $1 AND (used = TRUE OR expires_at < NOW())
            "#,
            user_id
        )
        .execute(db)
        .await?;

        Ok(())
    }

    /// Delete all expired and used tokens (global cleanup job)
    pub async fn cleanup_all_expired_tokens(db: &PgPool) -> Result<u64> {
        let result = sqlx::query!(
            r#"
            DELETE FROM password_reset_tokens
            WHERE used = TRUE OR expires_at < NOW()
            "#
        )
        .execute(db)
        .await?;

        Ok(result.rows_affected())
    }
}
