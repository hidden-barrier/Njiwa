use std::time{SystemTime, UNIX_EPOCH};
use Argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2, PasswordHash, PasswordVerifier,
};
use axum::{extract::State, http::StatusCode, Json};
use jsonwebtoken::{encode, Encoding, Header};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    QueryFilter,
};
use crate::entities::users;
use crate::models::{Claims, Login, LoginResponse, Signup};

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
    let parsed_hash = PasswordHash::new(&user.password_hash)
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Argon2::default()
    .verify_password(user_login.password.as_bytes(), &parsed_hash)
    .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let exp = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_secs() as usize
    + 60 * 60 * 24; //24 hours

    let claims = Claims {sub: user.id, exp};
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET not set");

    let token = encode(
        &Header::default(),
                       &claims,
                       &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse {token}))
}

pub async fn signup(
    State(conn): State<DatabaseConnection>,
                Json(user_signup): Json<Signup>,
) -> StatusCode {
    let salt = SaltString::generate(&mut OsRng);
    let hash = match Argon2::default().hash_password(user_signup.password.as_bytes(), &salt) {
        Ok(h) => h.to_string(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };
    let new_user = users::ActiveModel {
        username: Set(user_signup.username),
        firstname: Set(user_signup.firstname),
        lastname: Set(user_signup.lastname),
        phone: Set(user_signup.phone),
        email: Set(user_signup.email),
        password_hash: Set(hash),
        ..Default::default()
    };
    match new_user.insert(&conn).await {
        Ok(_) => StatusCode::CREATED,
        Err(_) => StatusCode::CONFLICT,
    }
}


