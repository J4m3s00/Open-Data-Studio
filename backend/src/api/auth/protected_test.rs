pub mod get {
    use actix_web::{HttpResponse, get};
    use serde_json::json;

    use crate::{auth::extractor::AuthUser, error::Result};

    #[get("protected-test")]
    pub async fn handle(auth_user: AuthUser) -> Result<HttpResponse> {
        Ok(HttpResponse::Ok().json(json!({
            "message": "This is a protected route!",
            "user_id": auth_user.user_id,
            "session_id": auth_user.session_id,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        })))
    }
}
