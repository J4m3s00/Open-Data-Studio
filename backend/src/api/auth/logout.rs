pub mod post {
    use actix_web::{HttpRequest, HttpResponse, cookie::Cookie, post, web};
    use sqlx::PgPool;

    use crate::{auth::hash_refresh_token, db::auth::Session, error::Result};

    #[post("logout")]
    pub async fn handle(db: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse> {
        if let Some(cookie) = req.cookie("refresh_token") {
            println!("Handling logout. Found a refresh token");
            let refresh_token = cookie.value();
            let token_hash = hash_refresh_token(refresh_token);

            if let Some(session) =
                Session::find_by_refresh_token_hash(db.get_ref(), &token_hash).await?
            {
                session.revoke(db.get_ref()).await?;
            }
        }
        let cookie = Cookie::build("refresh_token", "")
            .path("/")
            .max_age(actix_web::cookie::time::Duration::seconds(0))
            .finish();
        Ok(HttpResponse::Ok().cookie(cookie).finish())
    }
}
