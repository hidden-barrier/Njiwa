use axum::{
    extract::{State, Path}, 
    http::StatusCode, 
    Json
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, TransactionTrait
};

use crate::auth::AuthUser;
use crate::entities::{cart_items, order_items, orders, products};
use crate::models::{CheckoutResponse, OrderDetail, OrderLine, OrderSummary};

pub async fn checkout(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<(StatusCode, Json<CheckoutResponse>), StatusCode> {
    let txn =  conn
    .begin()
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rows = cart_items::Entity::find()
    .filter(cart_items::Column::UserId.eq(user_id))
    .find_also_related(products::Entity)
    .all(&txn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let lines: Vec<(cart_items::Model, products::Model)> = rows
    .into_iter()
    .filter_map(|(item, product)| product.map(|p| (item, p)))
    .collect();

    if lines.is_empty() {
        return Err(StatusCode::BAD_REQUEST); // Empty cart, txn rolls back to drop
    }

    let total: i64 = lines
    .iter()
    .map(|(item, p)| p.price * item.quantity as i64)
    .sum();

    let order = orders::ActiveModel {
        user_id: Set(user_id),
        total: Set(total),
        status: Set("pending".to_string()),
        ..Default::default()
    }
    .insert(&txn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let items: Vec<order_items::ActiveModel> = lines
    .iter()
    .map(|(item, p)| order_items::ActiveModel {
        order_id: Set(order.id),
        product_id: Set(Some(p.id)),
        name: Set(p.name.clone()),
        unit_price: Set(p.price),
        quantity: Set(item.quantity),
        ..Default::default()
    })
    .collect();

    order_items::Entity::insert_many(items)
    .exec(&txn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    cart_items::Entity::delete_many()
    .filter(cart_items::Column::UserId.eq(user_id))
    .exec(&txn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    txn.commit()
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::CREATED,
        Json(CheckoutResponse {
            order_id: order.id,
            total,
        }),
    ))
}

pub async fn list_orders(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<Vec<OrderSummary>>, StatusCode> {
    let found = orders::Entity::find()
    .filter(orders::Column::UserId.eq(user_id))
    .order_by_desc(orders::Column::CreatedAt)
    .all(&conn) 
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = found
    .into_iter()
    .map(|o| OrderSummary {
        id: o.id,
        total: o.total,
        status: o.status,
        created_at: o.created_at.to_rfc3339(),
    })
    .collect();

    Ok(Json(result))
}

pub async fn get_order(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(order_id): Path<i32>,
) -> Result<Json<OrderDetail>, StatusCode> {
    // Scoped by user_id, so someone else's order id looks like a missing one
    let order = orders::Entity::find_by_id(order_id)
    .filter(orders::Column::UserId.eq(user_id))
    .one(&conn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let items = order_items::Entity::find()
    .filter(order_items::Column::OrderId.eq(order.id))
    .order_by_asc(order_items::Column::Id)
    .all(&conn) 
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .into_iter()
    .map(|i| OrderLine {
        product_id: i.product_id,
        name: i.name,
        unit_price: i.unit_price,
        quantity: i.quantity,
        line_total: i.unit_price * i.quantity as i64,
    })
    .collect();

    Ok(Json(OrderDetail {
        id: order.id,
        total: order.total,
        status: order.status,
        created_at: order.created_at.to_rfc3339(),
        items,
    }))
}