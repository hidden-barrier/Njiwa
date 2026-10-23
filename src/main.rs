mod entities;
use entities::users;

use axum::{
    routing::{get, post, put, delete},
    Router,
    http::StatusCode,
    Json,
    extract::State,
};
use sea_orm::{
    Database,
    EntityTrait,
    ColumnTrait,
    DatabaseConnection,
    QueryFilter,
    ActiveModelTrait,
    ActiveValue::Set,
};
use serde::{Serialize, Deserialize};
use argon2::{
    Argon2,
    PasswordHash,
    PasswordVerifier,
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
};

#[derive(Deserialize)]
struct Login {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct Signup {
    username: String,
    firstname: String,
    lastname: String,
    phone: String,
    email: String,
    password: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
    let conn = Database::connect(url).await.unwrap();
    let app = Router::new()
    .route("/login", post(login))
    .route("/signup", post(signup))
    .with_state(conn);

    let listener =tokio::net::TcpListener::bind("127.0.0.1:2000")
    .await
    .unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn login(
    State(conn): State<DatabaseConnection>,
    Json(user_login): Json<Login>,
) -> StatusCode {
    let user = match users::Entity::find()
    .filter(users::Column::Email.eq(user_login.email))
    .one(&conn)
    .await
    {
        Ok(Some(u)) => u,
        Ok(None) => return StatusCode::UNAUTHORIZED,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };
    let parsed_hash = match PasswordHash::new(&user.password_hash) {
        Ok(h) => h,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };

    match Argon2::default().verify_password(user_login.password.as_bytes(), &parsed_hash) {
        Ok(_) => StatusCode::OK,
        Err(_) => StatusCode::UNAUTHORIZED,
    }
}

async fn signup(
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


