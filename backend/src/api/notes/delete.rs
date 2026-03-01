pub mod delete {
    use actix_web::{delete, web, HttpResponse};
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::{auth::extractor::AuthUser, db::notes, error::Result};

    #[delete("{id}")]
    pub async fn handle(
        auth_user: AuthUser,
        db: web::Data<PgPool>,
        id: web::Path<Uuid>,
    ) -> Result<HttpResponse> {
        notes::delete_note(db.get_ref(), *id, auth_user.user_id).await?;

        Ok(HttpResponse::NoContent().finish())
    }
}
