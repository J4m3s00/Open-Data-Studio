pub mod post {
    use actix_web::{HttpResponse, post, web};
    use sqlx::PgPool;

    use crate::{
        auth::{create_refresh_token_cookie, verify_password},
        db::{auth::create_session_and_issue_tokens, user::User},
        error::{Error, Result},
        models::auth::LoginRequest,
    };

    #[post("login")]
    pub async fn handle(
        db: web::Data<PgPool>,
        body: web::Json<LoginRequest>,
    ) -> Result<HttpResponse> {
        let email_or_username = body.email_or_username.to_lowercase();
        let password = body.password.as_str();

        let Some(user) =
            User::find_by_email_or_username(db.get_ref(), email_or_username.as_str()).await?
        else {
            return Err(Error::Unauthorized);
        };

        verify_password(password, &user.password_hash)?;

        let (token_resp, refresh_token) =
            create_session_and_issue_tokens(db.get_ref(), user.id, None).await?;

        let cookie = create_refresh_token_cookie(refresh_token);

        Ok(HttpResponse::Ok().cookie(cookie).json(token_resp))
    }
}
