use sqlx::PgPool;
use uuid::Uuid;

use crate::auth::HashedPassword;

#[derive(Debug)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub password_hash: HashedPassword,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl User {
    pub async fn create(
        db: &PgPool,
        username: &str,
        email: &str,
        password_hash: &HashedPassword,
    ) -> sqlx::Result<Self> {
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (username, email, password_hash)
            VALUES ($1, $2, $3)
            RETURNING id, username, email, created_at, password_hash
            "#,
            username,
            email,
            password_hash
        )
        .fetch_one(db)
        .await?;

        Ok(user)
    }

    pub async fn find_by_email(db: &PgPool, email: &str) -> sqlx::Result<Option<Self>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, username, email, created_at, password_hash
            FROM users
            WHERE email = $1
            "#,
            email
        )
        .fetch_optional(db)
        .await?;

        Ok(user)
    }

    pub async fn find_by_email_or_username(db: &PgPool, email_or_username: &str) -> sqlx::Result<Option<Self>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, username, email, created_at, password_hash
            FROM users
            WHERE email = $1 OR username = $1
            "#,
            email_or_username
        )
        .fetch_optional(db)
        .await?;

        Ok(user)
    }

    pub async fn find_by_id(db: &PgPool, user_id: Uuid) -> sqlx::Result<Option<Self>> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, username, email, created_at, password_hash
            FROM users
            WHERE id = $1
            "#,
            user_id
        )
        .fetch_optional(db)
        .await?;

        Ok(user)
    }

    pub async fn update_password(
        db: &PgPool,
        user_id: Uuid,
        new_password_hash: &HashedPassword,
    ) -> sqlx::Result<()> {
        sqlx::query!(
            r#"
            UPDATE users
            SET password_hash = $1
            WHERE id = $2
            "#,
            new_password_hash,
            user_id
        )
        .execute(db)
        .await?;

        Ok(())
    }
}
