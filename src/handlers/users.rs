use crate::entities::{password_reset_tokens, pending_signups, users};
use crate::models::{
    Claims, Login, LoginResponse, PasswordReset, PasswordResetRequest, Signup, VerifySignup,
};
use argon2::{
    Argon2, PasswordHash, PasswordVerifier,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::StatusCode,
};
use jsonwebtoken::{EncodingKey, Header, encode};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, DbErr,
    EntityTrait, QueryFilter, QuerySelect, SqlErr, TransactionTrait, sea_query::LockType,
};
use sha2::{Digest, Sha256};
use std::{
    net::SocketAddr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

use crate::auth::jwt_secret;

fn signup_db_status(error: DbErr) -> StatusCode {
    match error.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => StatusCode::CONFLICT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub async fn login(
    State(conn): State<DatabaseConnection>,
    Json(user_login): Json<Login>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let user = match users::Entity::find()
        .filter(users::Column::Email.eq(user_login.email))
        .one(&conn)
        .await
    {
        Ok(Some(u)) => u,
        Ok(None) => return Err(StatusCode::UNAUTHORIZED),
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };
    let parsed_hash =
        PasswordHash::new(&user.password_hash).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Argon2::default()
        .verify_password(user_login.password.as_bytes(), &parsed_hash)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let exp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
        + 60 * 60 * 24; //24 hours

    let claims = Claims {
        sub: user.id,
        exp,
        ver: user.token_version,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret().as_bytes()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse { token }))
}

pub async fn signup(
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    State(conn): State<DatabaseConnection>,
    Json(user_signup): Json<Signup>,
) -> Result<StatusCode, StatusCode> {
    let username = user_signup.username.trim().to_string();
    let email = user_signup.email.trim().to_lowercase();
    if username.is_empty()
        || email.is_empty()
        || !crate::email::is_valid_address(&email)
        || user_signup.firstname.trim().is_empty()
        || user_signup.lastname.trim().is_empty()
        || user_signup.password.len() < 8
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let source_ip_key = format!("signup-ip:{}", remote.ip());
    let email_key = format!("{:x}", Sha256::digest(email.as_bytes()));
    if !crate::rate_limit::allow_key("global", "signup-global", 60, Duration::from_secs(60))
        || !crate::rate_limit::allow_key(
            &source_ip_key,
            "signup-ip",
            10,
            Duration::from_secs(10 * 60),
        )
        || !crate::rate_limit::allow_key(
            &email_key,
            "signup-email",
            3,
            Duration::from_secs(60 * 60),
        )
    {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    let existing_user = users::Entity::find()
        .filter(
            Condition::any()
                .add(users::Column::Username.eq(&username))
                .add(users::Column::Email.eq(&email)),
        )
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if existing_user.is_some() {
        return Err(StatusCode::CONFLICT);
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = match Argon2::default().hash_password(user_signup.password.as_bytes(), &salt) {
        Ok(h) => h.to_string(),
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
    };

    let token = Uuid::new_v4().simple().to_string();
    let token_hash = format!("{:x}", Sha256::digest(token.as_bytes()));
    let now = chrono::Utc::now().fixed_offset();
    let expires_at = now
        .checked_add_signed(chrono::Duration::hours(24))
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let txn = conn
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    pending_signups::Entity::delete_many()
        .filter(pending_signups::Column::ExpiresAt.lte(now))
        .exec(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let existing_pending_username = pending_signups::Entity::find()
        .filter(pending_signups::Column::Username.eq(&username))
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if existing_pending_username
        .as_ref()
        .is_some_and(|pending| pending.email != email)
    {
        return Err(StatusCode::CONFLICT);
    }
    pending_signups::Entity::delete_many()
        .filter(pending_signups::Column::Email.eq(&email))
        .exec(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    pending_signups::ActiveModel {
        username: Set(username),
        firstname: Set(user_signup.firstname.trim().to_string()),
        lastname: Set(user_signup.lastname.trim().to_string()),
        phone: Set(user_signup.phone.trim().to_string()),
        email: Set(email.clone()),
        password_hash: Set(hash),
        token_hash: Set(token_hash),
        expires_at: Set(expires_at),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(signup_db_status)?;
    txn.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Err(error) = crate::email::send_verification_email(&email, &token).await {
        eprintln!("failed to send signup verification email: {error}");
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(StatusCode::ACCEPTED)
}

pub async fn verify_signup(
    State(conn): State<DatabaseConnection>,
    Json(request): Json<VerifySignup>,
) -> Result<StatusCode, StatusCode> {
    if request.token.len() != 32 || !request.token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let token_hash = format!("{:x}", Sha256::digest(request.token.as_bytes()));
    let txn = conn
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let pending = pending_signups::Entity::find()
        .filter(pending_signups::Column::TokenHash.eq(token_hash))
        .filter(pending_signups::Column::ExpiresAt.gt(chrono::Utc::now().fixed_offset()))
        .lock(LockType::Update)
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let existing_user = users::Entity::find()
        .filter(
            Condition::any()
                .add(users::Column::Username.eq(&pending.username))
                .add(users::Column::Email.eq(&pending.email)),
        )
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if existing_user.is_some() {
        return Err(StatusCode::CONFLICT);
    }

    users::ActiveModel {
        username: Set(pending.username.clone()),
        firstname: Set(pending.firstname.clone()),
        lastname: Set(pending.lastname.clone()),
        phone: Set(pending.phone.clone()),
        email: Set(pending.email.clone()),
        password_hash: Set(pending.password_hash.clone()),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(signup_db_status)?;
    pending_signups::Entity::delete_by_id(pending.id)
        .exec(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    txn.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

pub async fn request_password_reset(
    State(conn): State<DatabaseConnection>,
    Json(request): Json<PasswordResetRequest>,
) -> Result<StatusCode, StatusCode> {
    let email = request.email.trim().to_lowercase();
    if !crate::email::is_valid_address(&email) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let email_key = format!("{:x}", Sha256::digest(email.as_bytes()));
    if !crate::rate_limit::allow_key(
        &email_key,
        "password-reset-email",
        3,
        std::time::Duration::from_secs(60 * 60),
    ) || !crate::rate_limit::allow_key(
        "global",
        "password-reset-request",
        60,
        std::time::Duration::from_secs(60),
    ) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    let Some(user) = users::Entity::find()
        .filter(users::Column::Email.eq(&email))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    else {
        return Ok(StatusCode::ACCEPTED);
    };

    let token = Uuid::new_v4().simple().to_string();
    let token_hash = format!("{:x}", Sha256::digest(token.as_bytes()));
    let now = chrono::Utc::now().fixed_offset();
    let expires_at = now
        .checked_add_signed(chrono::Duration::minutes(30))
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let txn = conn
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let locked_user = users::Entity::find_by_id(user.id)
        .lock(LockType::Update)
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let Some(locked_user) = locked_user else {
        txn.commit()
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        return Ok(StatusCode::ACCEPTED);
    };

    password_reset_tokens::Entity::delete_many()
        .filter(password_reset_tokens::Column::UserId.eq(locked_user.id))
        .exec(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    password_reset_tokens::ActiveModel {
        user_id: Set(locked_user.id),
        token_hash: Set(token_hash),
        expires_at: Set(expires_at),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    txn.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Err(error) = crate::email::send_password_reset_email(&email, &token).await {
        eprintln!("failed to send password reset email: {error}");
    }

    Ok(StatusCode::ACCEPTED)
}

pub async fn reset_password(
    State(conn): State<DatabaseConnection>,
    Json(request): Json<PasswordReset>,
) -> Result<StatusCode, StatusCode> {
    if request.token.len() != 32
        || !request.token.bytes().all(|byte| byte.is_ascii_hexdigit())
        || request.password.len() < 8
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let token_hash = format!("{:x}", Sha256::digest(request.token.as_bytes()));
    if !crate::rate_limit::allow_key(
        &token_hash,
        "password-reset-token",
        10,
        std::time::Duration::from_secs(60),
    ) || !crate::rate_limit::allow_key(
        "global",
        "password-reset-complete",
        60,
        std::time::Duration::from_secs(60),
    ) {
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    let txn = conn
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let candidate = password_reset_tokens::Entity::find()
        .filter(password_reset_tokens::Column::TokenHash.eq(token_hash))
        .filter(password_reset_tokens::Column::ExpiresAt.gt(chrono::Utc::now().fixed_offset()))
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let user = users::Entity::find_by_id(candidate.user_id)
        .lock(LockType::Update)
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let reset_token = password_reset_tokens::Entity::find()
        .filter(password_reset_tokens::Column::Id.eq(candidate.id))
        .filter(password_reset_tokens::Column::UserId.eq(user.id))
        .filter(password_reset_tokens::Column::ExpiresAt.gt(chrono::Utc::now().fixed_offset()))
        .lock(LockType::Update)
        .one(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(request.password.as_bytes(), &salt)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string();

    let token_version = user
        .token_version
        .checked_add(1)
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut user_update: users::ActiveModel = user.into();
    user_update.password_hash = Set(password_hash);
    user_update.token_version = Set(token_version);
    user_update
        .update(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    password_reset_tokens::Entity::delete_many()
        .filter(password_reset_tokens::Column::UserId.eq(reset_token.user_id))
        .exec(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    txn.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}
