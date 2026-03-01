pub mod post {
    use actix_web::{post, web, HttpResponse};
    use sqlx::PgPool;

    use crate::{
        auth::extractor::AuthUser, db::notes, error::Result, models::notes::CreateNoteRequest,
    };

    #[post("")]
    pub async fn handle(
        auth_user: AuthUser,
        db: web::Data<PgPool>,
        req: web::Json<CreateNoteRequest>,
    ) -> Result<HttpResponse> {
        let note = notes::create_note(
            db.get_ref(),
            auth_user.user_id,
            &req.title,
            &req.content,
        )
        .await?;

        Ok(HttpResponse::Created().json(note))
    }
}
