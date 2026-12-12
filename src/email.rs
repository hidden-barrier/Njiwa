use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor, message::Mailbox,
    transport::smtp::authentication::Credentials,
};
use std::str::FromStr;

pub fn is_valid_address(address: &str) -> bool {
    Mailbox::from_str(address).is_ok()
}

pub async fn send_verification_email(to: &str, token: &str) -> Result<(), String> {
    let site_origin =
        std::env::var("SITE_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let verification_url = format!(
        "{}/verify-email?token={token}",
        site_origin.trim_end_matches('/')
    );
    send_email(
        to,
        "Verify your Njiwa email address",
        &format!(
            "Verify your email address to create your Njiwa account:\n\n{verification_url}\n\nThis link expires in 24 hours. If you did not request this, you can ignore this email."
        ),
    )
    .await
}

pub async fn send_password_reset_email(to: &str, token: &str) -> Result<(), String> {
    let site_origin =
        std::env::var("SITE_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let reset_url = format!(
        "{}/reset-password?token={token}",
        site_origin.trim_end_matches('/')
    );
    send_email(
        to,
        "Reset your Njiwa password",
        &format!(
            "A password reset was requested for your Njiwa account.\n\nChoose a new password here:\n{reset_url}\n\nThis link expires in 30 minutes. If you did not request this, you can ignore this email."
        ),
    )
    .await
}

async fn send_email(to: &str, subject: &str, body: &str) -> Result<(), String> {
    let host = std::env::var("SMTP_HOST").map_err(|_| "SMTP_HOST is not configured".to_string())?;
    let port = std::env::var("SMTP_PORT")
        .unwrap_or_else(|_| "587".to_string())
        .parse::<u16>()
        .map_err(|_| "SMTP_PORT must be a valid port number".to_string())?;
    let from = std::env::var("SMTP_FROM").map_err(|_| "SMTP_FROM is not configured".to_string())?;
    let username = std::env::var("SMTP_USERNAME").ok();
    let password = std::env::var("SMTP_PASSWORD").ok();

    let from = Mailbox::from_str(&from).map_err(|e| format!("invalid SMTP_FROM: {e}"))?;
    let to = Mailbox::from_str(to).map_err(|e| format!("invalid recipient email: {e}"))?;
    let message = Message::builder()
        .from(from)
        .to(to)
        .subject(subject)
        .body(body.to_string())
        .map_err(|e| format!("could not build verification email: {e}"))?;

    let builder = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)
        .map_err(|e| format!("invalid SMTP host: {e}"))?
        .port(port);
    let transport = match (username, password) {
        (Some(username), Some(password)) => builder
            .credentials(Credentials::new(username, password))
            .build(),
        (None, None) => builder.build(),
        _ => return Err("SMTP_USERNAME and SMTP_PASSWORD must both be set".to_string()),
    };

    transport
        .send(message)
        .await
        .map(|_| ())
        .map_err(|e| format!("SMTP delivery failed: {e}"))
}
