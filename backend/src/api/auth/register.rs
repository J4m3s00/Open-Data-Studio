pub mod post {
    use crate::{
        auth::{create_refresh_token_cookie, hash_password},
        db::{auth::create_session_and_issue_tokens, user::User},
        error::Result,
        models::auth::RegisterRequest,
    };
    use actix_web::{HttpResponse, post, web};
    use sqlx::PgPool;

    #[post("register")]
    pub async fn handle(
        db: web::Data<PgPool>,
        body: web::Json<RegisterRequest>,
    ) -> Result<HttpResponse> {
        let email = body.email.to_lowercase();
        let password = &body.password;
        let username = &body.username;

        let password_hash = hash_password(password);

        let user = User::create(db.get_ref(), username, email.as_str(), &password_hash).await?;

        let (token_resp, refresh_token) =
            create_session_and_issue_tokens(db.get_ref(), user.id, None).await?;

        let cookie = create_refresh_token_cookie(refresh_token);

        Ok(HttpResponse::Ok().cookie(cookie).json(token_resp))
    }
}
