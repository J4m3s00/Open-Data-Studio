use crate::{error::Result, models::notes::NoteResponse};
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
struct NoteRow {
    id: Uuid,
    title: String,
    content: String,
    user_id: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<NoteRow> for NoteResponse {
    fn from(row: NoteRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            content: row.content,
            user_id: row.user_id,
            created_at: row.created_at.to_rfc3339(),
            updated_at: row.updated_at.to_rfc3339(),
        }
    }
}

pub async fn create_note(
    pool: &PgPool,
    user_id: Uuid,
    title: &str,
    content: &str,
) -> Result<NoteResponse> {
    let row = sqlx::query_as::<_, NoteRow>(
        r#"
        INSERT INTO notes (title, content, user_id)
        VALUES ($1, $2, $3)
        RETURNING id, title, content, user_id, created_at, updated_at
        "#,
    )
    .bind(title)
    .bind(content)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(row.into())
}

pub async fn get_note_by_id(pool: &PgPool, note_id: Uuid, user_id: Uuid) -> Result<NoteResponse> {
    let row = sqlx::query_as::<_, NoteRow>(
        r#"
        SELECT id, title, content, user_id, created_at, updated_at
        FROM notes
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(note_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(row.into())
}

pub async fn get_user_notes(pool: &PgPool, user_id: Uuid) -> Result<Vec<NoteResponse>> {
    let rows = sqlx::query_as::<_, NoteRow>(
        r#"
        SELECT id, title, content, user_id, created_at, updated_at
        FROM notes
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(|r| r.into()).collect())
}

pub async fn update_note(
    pool: &PgPool,
    note_id: Uuid,
    user_id: Uuid,
    title: Option<&str>,
    content: Option<&str>,
) -> Result<NoteResponse> {
    let row = sqlx::query_as::<_, NoteRow>(
        r#"
        UPDATE notes
        SET
            title = COALESCE($1, title),
            content = COALESCE($2, content),
            updated_at = NOW()
        WHERE id = $3 AND user_id = $4
        RETURNING id, title, content, user_id, created_at, updated_at
        "#,
    )
    .bind(title)
    .bind(content)
    .bind(note_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;

    Ok(row.into())
}

pub async fn delete_note(pool: &PgPool, note_id: Uuid, user_id: Uuid) -> Result<()> {
    sqlx::query(
        r#"
        DELETE FROM notes
        WHERE id = $1 AND user_id = $2
        "#,
    )
    .bind(note_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}
