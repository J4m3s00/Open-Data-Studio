pub mod post {
    use actix_web::{HttpResponse, post, web};
    use sqlx::PgPool;

    use crate::{
        auth::{hash_password, hash_refresh_token},
        db::{password_reset::PasswordResetToken, user::User},
        error::{Error, Result},
        models::auth::ResetPasswordRequest,
    };

    #[post("reset-password")]
    pub async fn handle(
        db: web::Data<PgPool>,
        body: web::Json<ResetPasswordRequest>,
    ) -> Result<HttpResponse> {
        let token_hash = hash_refresh_token(&body.token);

        // Find the reset token
        let reset_token = match PasswordResetToken::find_by_hash(db.get_ref(), &token_hash).await? {
            Some(token) => token,
            None => return Err(Error::Unauthorized),
        };

        // Validate token
        if !reset_token.is_valid() {
            return Err(Error::Unauthorized);
        }

        // Hash the new password
        let new_password_hash = hash_password(&body.new_password);

        // Update user's password
        User::update_password(db.get_ref(), reset_token.user_id, &new_password_hash).await?;

        // Mark token as used
        reset_token.mark_as_used(db.get_ref()).await?;

        // Revoke all active sessions for this user (security best practice)
        sqlx::query!(
            r#"
            UPDATE sessions
            SET revoked = TRUE, revoked_at = NOW()
            WHERE user_id = $1 AND revoked = FALSE
            "#,
            reset_token.user_id
        )
        .execute(db.get_ref())
        .await?;

        Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "Password has been reset successfully. All sessions have been revoked."
        })))
    }
}
