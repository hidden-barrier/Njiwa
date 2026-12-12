use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::entities::{orders, payments};
use crate::models::{PayRequest, PayResponse};

pub async fn pay_order(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(order_id): Path<i32>,
    Json(body): Json<PayRequest>,
) -> Result<(StatusCode, Json<PayResponse>), StatusCode> {
    if body.provider != "airtel" {
        return Err(StatusCode::NOT_IMPLEMENTED); //TNM Mpamba not built yet
    }
    let phone = body.phone.trim().to_string();
    if phone.len() < 9 || !phone.chars().all(|c| c.is_ascii_digit() || c == '+') {
        return Err(StatusCode::BAD_REQUEST);
    }

    // must be this user's order, and still unpaid
    let order = orders::Entity::find_by_id(order_id)
        .filter(orders::Column::UserId.eq(user_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if order.status != "pending" {
        return Err(StatusCode::CONFLICT);
    }

    // dont charge twice while a request is still in flight
    let in_flight = payments::Entity::find()
        .filter(payments::Column::OrderId.eq(order.id))
        .filter(payments::Column::Status.eq("pending"))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if in_flight.is_some() {
        return Err(StatusCode::CONFLICT);
    }

    let reference = Uuid::new_v4().to_string();

    let payment = payments::ActiveModel {
        order_id: Set(order.id),
        provider: Set(body.provider.clone()),
        phone: Set(phone.clone()),
        amount: Set(order.total), // alwsys from the order, never from the client
        status: Set("pending".to_string()),
        reference: Set(reference.clone()),
        ..Default::default()
    }
    .insert(&conn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match crate::airtel::collect(&phone, order.total, &reference).await {
        Ok(Some(provider_ref)) => {
            let mut am: payments::ActiveModel = payment.clone().into();
            am.provider_ref = Set(Some(provider_ref));
            am.update(&conn)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
        Ok(None) => {}
        Err(_) => {
            let mut am: payments::ActiveModel = payment.into();
            am.status = Set("failed".to_string());
            am.update(&conn).await.ok();
            return Err(StatusCode::BAD_GATEWAY);
        }
    }

    // 202: the customer still has to approve the prompt on their phone
    Ok((
        StatusCode::ACCEPTED,
        Json(PayResponse {
            payment_id: payment.id,
            reference,
            status: "pending".to_string(),
        }),
    ))
}
