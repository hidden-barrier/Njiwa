use axum::{
    extract::FromRequestParts,
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
};
use jsonwebtoken::{DecodingKey, Validation, decode};
use sea_orm::{DatabaseConnection, EntityTrait};
use std::sync::OnceLock;

use crate::entities::users;
use crate::models::Claims;

static JWT_SECRET: OnceLock<String> = OnceLock::new();

pub fn jwt_secret() -> &'static str {
    JWT_SECRET.get_or_init(|| std::env::var("JWT_SECRET").expect("JWT_SECRET not set"))
}

pub struct AuthUser(pub i32);
impl FromRequestParts<DatabaseConnection> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        conn: &DatabaseConnection,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let token = header
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(jwt_secret().as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

        let user = users::Entity::find_by_id(data.claims.sub)
            .one(conn)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::UNAUTHORIZED)?;
        if user.token_version != data.claims.ver {
            return Err(StatusCode::UNAUTHORIZED);
        }

        Ok(AuthUser(data.claims.sub))
    }
}

#[allow(dead_code)]
pub struct AdminUser(pub i32);

impl FromRequestParts<DatabaseConnection> for AdminUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        conn: &DatabaseConnection,
    ) -> Result<Self, Self::Rejection> {
        let AuthUser(id) = AuthUser::from_request_parts(parts, conn).await?;

        let user = users::Entity::find_by_id(id)
            .one(conn)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::UNAUTHORIZED)?;

        if user.role != "admin" {
            return Err(StatusCode::FORBIDDEN);
        }

        Ok(AdminUser(id))
    }
}
