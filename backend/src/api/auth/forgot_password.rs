pub mod post {
    use actix_web::{HttpResponse, post, web};
    use sqlx::PgPool;

    use crate::{
        auth::{generate_refresh_token, hash_refresh_token},
        db::{password_reset::PasswordResetToken, user::User},
        email::{password_reset_email, send_email},
        error::Result,
        models::auth::ForgotPasswordRequest,
    };

    #[post("forgot-password")]
    pub async fn handle(
        db: web::Data<PgPool>,
        body: web::Json<ForgotPasswordRequest>,
    ) -> Result<HttpResponse> {
        let email = body.email.to_lowercase();

        // Find user by email - but don't reveal if email exists or not
        let user = match User::find_by_email(db.get_ref(), &email).await? {
            Some(user) => user,
            None => {
                // Return success even if user doesn't exist (prevent email enumeration)
                return Ok(HttpResponse::Ok().json(serde_json::json!({
                    "message": "If the email exists, a password reset link has been sent"
                })));
            }
        };

        // Generate reset token (random, similar to refresh token)
        let reset_token = generate_refresh_token();
        let token_hash = hash_refresh_token(&reset_token);

        // Create password reset token in database
        PasswordResetToken::create(db.get_ref(), user.id, &token_hash).await?;

        // Clean up old tokens for this user
        PasswordResetToken::cleanup_old_tokens(db.get_ref(), user.id).await?;

        // Send password reset email
        let (subject, body) = password_reset_email(&user.username, &reset_token);

        // Don't fail the request if email fails - log it instead
        if let Err(e) = send_email(&user.email, &subject, &body).await {
            tracing::error!("Failed to send password reset email to {}: {}", user.email, e);
        }

        Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "If the email exists, a password reset link has been sent"
        })))
    }
}
