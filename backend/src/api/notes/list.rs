pub mod get {
    use actix_web::{get, web, HttpResponse};
    use sqlx::PgPool;

    use crate::{auth::extractor::AuthUser, db::notes, error::Result};

    #[get("")]
    pub async fn handle(auth_user: AuthUser, db: web::Data<PgPool>) -> Result<HttpResponse> {
        let notes = notes::get_user_notes(db.get_ref(), auth_user.user_id).await?;

        Ok(HttpResponse::Ok().json(notes))
    }
}
