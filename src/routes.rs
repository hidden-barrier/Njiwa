use axum::{routing::post, Router};
use sea_orm::Databaseconnection;

use crate::handlers::users::{login, signup};

pub fn app() -> Router {
    Router::new()
    .route("/login", post(login))
    .route("/signup", post(signup))
    .with_state(conn)
}
