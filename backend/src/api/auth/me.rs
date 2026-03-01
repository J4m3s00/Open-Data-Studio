pub mod get {
    use actix_web::{HttpResponse, get, web};
    use serde_json::json;
    use sqlx::PgPool;

    use crate::{auth::extractor::AuthUser, db::user::User, error::Result};

    #[get("me")]
    pub async fn handle(auth_user: AuthUser, db: web::Data<PgPool>) -> Result<HttpResponse> {
        let user = User::find_by_id(db.get_ref(), auth_user.user_id)
            .await?
            .ok_or(crate::error::Error::NotFound)?;

        Ok(HttpResponse::Ok().json(json!({
            "id": user.id,
            "username": user.username,
            "email": user.email,
        })))
    }
}
