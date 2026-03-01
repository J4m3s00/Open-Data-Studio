pub mod post {
    use actix_web::{HttpRequest, HttpResponse, post, web};
    use sqlx::PgPool;
    use tracing::warn;

    use crate::{
        auth::{create_refresh_token_cookie, generate_refresh_token, hash_refresh_token, jwt::generate_jwt},
        db::auth::{Session, TokenHistory},
        error::{Error, Result},
    };

    #[post("refresh")]
    pub async fn handle(db: web::Data<PgPool>, req: HttpRequest) -> Result<HttpResponse> {
        let Some(cookie) = req.cookie("refresh_token") else {
            return Err(Error::AuthenticationError(
                "No refresh cookie set".to_string(),
            ));
        };

        let refresh_token = cookie.value();
        let token_hash = hash_refresh_token(refresh_token);

        let token_history = TokenHistory::find_by_token_hash(db.get_ref(), &token_hash).await?;

        match token_history {
            None => return Err(Error::Unauthorized),
            Some(token) => {
                let Some(session) = Session::find_by_id(db.get_ref(), token.session_id).await?
                else {
                    return Err(Error::Unauthorized);
                };

                if token.used {
                    Session::revoke_family(db.get_ref(), &session.token_family_id).await?;
                    warn!(
                        "Detected reuse of refresh token for session {} of user_id {}, revoked entire family",
                        session.id, session.user_id
                    );
                    return Err(Error::Unauthorized);
                }

                token.set_used(db.get_ref()).await?;

                let new_refresh = generate_refresh_token();
                let new_hash = hash_refresh_token(&new_refresh);

                session.append_to_history(db.get_ref(), &new_hash).await?;

                let jwt = generate_jwt(&session.user_id, &session.id);
                let cookie = create_refresh_token_cookie(new_refresh);

                return Ok(HttpResponse::Ok().cookie(cookie).json(jwt));
            }
        }
    }
}
