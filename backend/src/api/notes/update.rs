pub mod patch {
    use actix_web::{patch, web, HttpResponse};
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::{
        auth::extractor::AuthUser, db::notes, error::Result, models::notes::UpdateNoteRequest,
    };

    #[patch("{id}")]
    pub async fn handle(
        auth_user: AuthUser,
        db: web::Data<PgPool>,
        id: web::Path<Uuid>,
        req: web::Json<UpdateNoteRequest>,
    ) -> Result<HttpResponse> {
        let note = notes::update_note(
            db.get_ref(),
            *id,
            auth_user.user_id,
            req.title.as_deref(),
            req.content.as_deref(),
        )
        .await?;

        Ok(HttpResponse::Ok().json(note))
    }
}
