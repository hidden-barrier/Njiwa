use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor, message::Mailbox,
    transport::smtp::authentication::Credentials,
};
use std::{env, str::FromStr};

pub fn is_valid_address(address: &str) -> bool {
    Mailbox::from_str(address).is_ok()
}

pub fn validate_production_config() -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Ok(());
    }

    let site_origin = required_env("SITE_ORIGIN")?;
    validate_https_origin(&site_origin)?;

    let host = required_env("SMTP_HOST")?;
    if host.trim().is_empty() {
        return Err("SMTP_HOST must not be empty".to_string());
    }
    AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)
        .map_err(|e| format!("invalid SMTP host: {e}"))?;

    let port = env::var("SMTP_PORT")
        .unwrap_or_else(|_| "587".to_string())
        .parse::<u16>()
        .map_err(|_| "SMTP_PORT must be a valid port number".to_string())?;
    if port == 0 {
        return Err("SMTP_PORT must be greater than zero".to_string());
    }

    let from = required_env("SMTP_FROM")?;
    Mailbox::from_str(&from).map_err(|e| format!("invalid SMTP_FROM: {e}"))?;

    let username = required_env("SMTP_USERNAME")?;
    if username.trim().is_empty() {
        return Err("SMTP_USERNAME must not be empty".to_string());
    }
    let password = required_env("SMTP_PASSWORD")?;
    if password.is_empty() {
        return Err("SMTP_PASSWORD must not be empty".to_string());
    }

    if !parse_smtp_starttls(env::var("SMTP_USE_STARTTLS").ok().as_deref())? {
        return Err("SMTP_USE_STARTTLS must be true in production".to_string());
    }

    Ok(())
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
        "Verify your Luxeora email address",
        &format!(
            "Verify your email address to create your Luxeora account:\n\n{verification_url}\n\nThis link expires in 24 hours. If you did not request this, you can ignore this email."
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
        "Reset your Luxeora password",
        &format!(
            "A password reset was requested for your Luxeora account.\n\nChoose a new password here:\n{reset_url}\n\nThis link expires in 30 minutes. If you did not request this, you can ignore this email."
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
    let starttls_setting = match env::var("SMTP_USE_STARTTLS") {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(env::VarError::NotUnicode(_)) => {
            return Err("SMTP_USE_STARTTLS must be valid text".to_string());
        }
    };
    let use_starttls = parse_smtp_starttls(starttls_setting.as_deref())?;

    let from = Mailbox::from_str(&from).map_err(|e| format!("invalid SMTP_FROM: {e}"))?;
    let to = Mailbox::from_str(to).map_err(|e| format!("invalid recipient email: {e}"))?;
    let message = Message::builder()
        .from(from)
        .to(to)
        .subject(subject)
        .body(body.to_string())
        .map_err(|e| format!("could not build verification email: {e}"))?;

    let builder = if use_starttls {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)
            .map_err(|e| format!("invalid SMTP host: {e}"))?
    } else {
        if !cfg!(debug_assertions) {
            return Err("plaintext SMTP is only allowed in development builds".to_string());
        }
        if username.is_some() || password.is_some() {
            return Err("SMTP authentication requires STARTTLS".to_string());
        }
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&host)
    }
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

fn parse_smtp_starttls(value: Option<&str>) -> Result<bool, String> {
    value
        .unwrap_or("true")
        .parse()
        .map_err(|_| "SMTP_USE_STARTTLS must be true or false".to_string())
}

fn required_env(key: &str) -> Result<String, String> {
    env::var(key).map_err(|_| format!("{key} is not configured"))
}

fn validate_https_origin(origin: &str) -> Result<(), String> {
    let origin = origin.trim_end_matches('/');
    let authority = origin
        .strip_prefix("https://")
        .filter(|authority| !authority.is_empty());
    match authority {
        Some(authority)
            if !authority.contains('/')
                && !authority.contains('?')
                && !authority.contains('#')
                && !authority.chars().any(char::is_whitespace) =>
        {
            Ok(())
        }
        _ => Err("SITE_ORIGIN must be an HTTPS origin without a path".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_smtp_starttls, validate_https_origin};

    #[test]
    fn smtp_uses_starttls_by_default() {
        assert!(parse_smtp_starttls(None).unwrap());
    }

    #[test]
    fn smtp_starttls_setting_parses_boolean_values() {
        assert!(parse_smtp_starttls(Some("true")).unwrap());
        assert!(!parse_smtp_starttls(Some("false")).unwrap());
        assert!(parse_smtp_starttls(Some("sometimes")).is_err());
    }

    #[test]
    fn production_site_origin_must_be_https_and_have_no_path() {
        assert!(validate_https_origin("https://njiwa.example").is_ok());
        assert!(validate_https_origin("https://njiwa.example/").is_ok());
        assert!(validate_https_origin("http://njiwa.example").is_err());
        assert!(validate_https_origin("https://njiwa.example/app").is_err());
    }
}
