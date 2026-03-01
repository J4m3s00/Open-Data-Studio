pub mod get {
    use actix_web::{get, web, HttpResponse};
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::{auth::extractor::AuthUser, db::notes, error::Result};

    #[get("{id}")]
    pub async fn handle(
        auth_user: AuthUser,
        db: web::Data<PgPool>,
        id: web::Path<Uuid>,
    ) -> Result<HttpResponse> {
        let note = notes::get_note_by_id(db.get_ref(), *id, auth_user.user_id).await?;

        Ok(HttpResponse::Ok().json(note))
    }
}
