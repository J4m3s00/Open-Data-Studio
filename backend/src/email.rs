use lettre::{
    Message, SmtpTransport, Transport, message::Mailbox, message::header::ContentType,
    transport::smtp::authentication::Credentials,
};

use crate::{config, error::Result};

pub async fn send_email(to: &str, subject: &str, body: &str) -> Result<()> {
    tracing::info!("Attempting to send email to: {}", to);
    tracing::info!(
        "SMTP config: host={}, port={}, user={}, password={}",
        config::CONFIG.smtp_host,
        config::CONFIG.smtp_port,
        config::CONFIG.smtp_username,
        config::CONFIG.smtp_password
    );

    let from = Mailbox::new(
        Some(config::CONFIG.smtp_from_name.clone()),
        config::CONFIG.smtp_from_email.parse().unwrap(),
    );

    let email = Message::builder()
        .from(from)
        .to(to.parse().unwrap())
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body.to_string())
        .unwrap();

    let creds = Credentials::new(
        config::CONFIG.smtp_username.clone(),
        config::CONFIG.smtp_password.clone(),
    );

    tracing::info!("Building SMTP transport...");
    let mailer = SmtpTransport::relay(&config::CONFIG.smtp_host)
        .map_err(|e| {
            tracing::error!("Failed to create SMTP transport: {}", e);
            crate::error::Error::AuthenticationError(format!("SMTP relay error: {}", e))
        })?
        .credentials(creds)
        .port(config::CONFIG.smtp_port)
        .build();

    // Send email in blocking thread to avoid blocking async runtime
    tracing::debug!("Sending email...");
    tokio::task::spawn_blocking(move || mailer.send(&email))
        .await
        .map_err(|e| {
            tracing::error!("Task join error: {}", e);
            crate::error::Error::AuthenticationError(format!("Task error: {}", e))
        })?
        .map_err(|e| {
            tracing::error!("SMTP send error: {:?}", e);
            crate::error::Error::AuthenticationError(format!("Failed to send email: {}", e))
        })?;

    tracing::info!("Email sent successfully to: {}", to);
    Ok(())
}

pub fn password_reset_email(username: &str, reset_token: &str) -> (String, String) {
    let subject = "Password Reset Request".to_string();

    // In production, this should be your actual frontend URL
    let reset_url = format!(
        "{}/reset-password?token={}",
        config::CONFIG.frontend_origin,
        reset_token
    );

    let body = format!(
        "Hello {},\n\n\
        You requested a password reset for your account.\n\n\
        Click the link below to reset your password:\n\
        {}\n\n\
        This link will expire in 1 hour.\n\n\
        If you did not request this reset, please ignore this email.\n\n\
        Best regards,\n\
        The Team",
        username, reset_url
    );

    (subject, body)
}
