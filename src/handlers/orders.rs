use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::Set,
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionTrait,
    sea_query::{Expr, LockType},
};
use std::collections::HashMap;

use crate::auth::AuthUser;
use crate::entities::{cart_items, conversations, order_items, orders, products, users};
use crate::handlers::cart::deal_price;
use crate::models::{
    CheckoutResponse, Contact, OrderDetail, OrderLine, PendingSalesCount, SetStatus,
};

pub async fn checkout(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<(StatusCode, Json<CheckoutResponse>), StatusCode> {
    let txn = conn
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rows = cart_items::Entity::find()
        .filter(cart_items::Column::UserId.eq(user_id))
        .find_also_related(products::Entity)
        .lock(LockType::Update)
        .all(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let lines: Vec<(cart_items::Model, products::Model)> = rows
        .into_iter()
        .filter_map(|(item, product)| product.map(|p| (item, p)))
        .collect();

    if lines.is_empty() {
        return Err(StatusCode::BAD_REQUEST); // empty cart, txn rolls back on drop
    }
    if lines.iter().any(|(_, p)| p.seller_id == user_id) {
        return Err(StatusCode::CONFLICT); // own product still in the cart
    }

    // negotiated prices this buyer has agreed with sellers
    let product_ids: Vec<i32> = lines.iter().map(|(_, p)| p.id).collect();
    let deal_rows = conversations::Entity::find()
        .filter(conversations::Column::BuyerId.eq(user_id))
        .filter(conversations::Column::ProductId.is_in(product_ids.clone()))
        .filter(conversations::Column::AgreedPrice.is_not_null())
        .lock(LockType::Update)
        .all(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let deals: HashMap<i32, i64> = deal_rows
        .iter()
        .filter_map(|c| c.agreed_price.map(|price| (c.product_id, price)))
        .collect();
    let unit = |p: &products::Model| deal_price(p.price, deals.get(&p.id).copied());

    // one order per seller
    let mut by_seller: HashMap<i32, Vec<(cart_items::Model, products::Model)>> = HashMap::new();
    for line in &lines {
        by_seller
            .entry(line.1.seller_id)
            .or_default()
            .push((line.0.clone(), line.1.clone()));
    }

    let mut order_ids = Vec::new();
    for (seller_id, group) in by_seller {
        let total: i64 = group
            .iter()
            .map(|(item, p)| unit(p) * item.quantity as i64)
            .sum();

        let order = orders::ActiveModel {
            user_id: Set(user_id),
            seller_id: Set(seller_id),
            total: Set(total),
            status: Set("pending".to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let items: Vec<order_items::ActiveModel> = group
            .iter()
            .map(|(item, p)| order_items::ActiveModel {
                order_id: Set(order.id),
                product_id: Set(Some(p.id)),
                name: Set(p.name.clone()),
                unit_price: Set(unit(p)),
                quantity: Set(item.quantity),
                ..Default::default()
            })
            .collect();

        order_items::Entity::insert_many(items)
            .exec(&txn)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        order_ids.push(order.id);
    }
    order_ids.sort();

    // Consume only deals at the exact price used to create this checkout.
    for deal in deal_rows {
        if let Some(agreed_price) = deal.agreed_price {
            let product = lines
                .iter()
                .find(|(_, p)| p.id == deal.product_id)
                .map(|(_, p)| p);
            if product.is_some_and(|p| deal_price(p.price, Some(agreed_price)) == agreed_price) {
                conversations::Entity::update_many()
                    .col_expr(conversations::Column::AgreedPrice, Expr::value(None::<i64>))
                    .filter(conversations::Column::Id.eq(deal.id))
                    .filter(conversations::Column::AgreedPrice.eq(agreed_price))
                    .exec(&txn)
                    .await
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            }
        }
    }

    cart_items::Entity::delete_many()
        .filter(cart_items::Column::UserId.eq(user_id))
        .exec(&txn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    txn.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(CheckoutResponse { order_ids })))
}

// buyer_view: contact shown is the seller; otherwise it's the buyer
async fn build_details(
    conn: &DatabaseConnection,
    found: Vec<orders::Model>,
    buyer_view: bool,
) -> Result<Vec<OrderDetail>, StatusCode> {
    let other = |o: &orders::Model| if buyer_view { o.seller_id } else { o.user_id };

    let order_ids: Vec<i32> = found.iter().map(|o| o.id).collect();
    let other_ids: Vec<i32> = found.iter().map(|o| other(o)).collect();

    let items = order_items::Entity::find()
        .filter(order_items::Column::OrderId.is_in(order_ids))
        .order_by_asc(order_items::Column::Id)
        .all(conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let people = users::Entity::find()
        .filter(users::Column::Id.is_in(other_ids))
        .all(conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(found
        .into_iter()
        .map(|o| {
            let contact = people
                .iter()
                .find(|u| u.id == other(&o))
                .map(|u| Contact {
                    name: format!("{} {}", u.firstname, u.lastname),
                    phone: u.phone.clone(),
                })
                .unwrap_or(Contact {
                    name: "Unknown".to_string(),
                    phone: String::new(),
                });

            let lines = items
                .iter()
                .filter(|i| i.order_id == o.id)
                .map(|i| OrderLine {
                    product_id: i.product_id,
                    name: i.name.clone(),
                    unit_price: i.unit_price,
                    quantity: i.quantity,
                    line_total: i.unit_price * i.quantity as i64,
                })
                .collect();

            OrderDetail {
                id: o.id,
                total: o.total,
                status: o.status,
                created_at: o.created_at.to_rfc3339(),
                contact,
                items: lines,
            }
        })
        .collect())
}

pub async fn list_orders(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<Vec<OrderDetail>>, StatusCode> {
    let found = orders::Entity::find()
        .filter(orders::Column::UserId.eq(user_id))
        .order_by_desc(orders::Column::CreatedAt)
        .order_by_desc(orders::Column::Id)
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(build_details(&conn, found, true).await?))
}

pub async fn seller_orders(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<Vec<OrderDetail>>, StatusCode> {
    let found = orders::Entity::find()
        .filter(orders::Column::SellerId.eq(user_id))
        .order_by_desc(orders::Column::CreatedAt)
        .order_by_desc(orders::Column::Id)
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(build_details(&conn, found, false).await?))
}

pub async fn pending_sales_count(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<PendingSalesCount>, StatusCode> {
    let count = orders::Entity::find()
        .filter(orders::Column::SellerId.eq(user_id))
        .filter(orders::Column::Status.eq("pending"))
        .count(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(PendingSalesCount { count }))
}

async fn close_order(
    conn: &DatabaseConnection,
    order: orders::Model,
    status: &str,
) -> Result<StatusCode, StatusCode> {
    if order.status != "pending" {
        return Err(StatusCode::CONFLICT); // already closed
    }
    let mut am: orders::ActiveModel = order.into();
    am.status = Set(status.to_string());
    am.update(conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::OK)
}

// seller marks an order completed or cancelled
pub async fn set_order_status(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(order_id): Path<i32>,
    Json(body): Json<SetStatus>,
) -> Result<StatusCode, StatusCode> {
    if body.status != "completed" && body.status != "cancelled" {
        return Err(StatusCode::BAD_REQUEST);
    }
    let order = orders::Entity::find_by_id(order_id)
        .filter(orders::Column::SellerId.eq(user_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    close_order(&conn, order, &body.status).await
}

// buyer cancels their own pending order
pub async fn cancel_order(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(order_id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    let order = orders::Entity::find_by_id(order_id)
        .filter(orders::Column::UserId.eq(user_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    close_order(&conn, order, "cancelled").await
}
