use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, DbErr::Conn, EntityTrait,
    QueryFilter, QueryOrder,
};

use crate::auth::AuthUser;
use crate::entities::{cart_items, product_images, products};
use crate::models::{AddToCart, CartLine, CartView, UpdateCartItem};

pub async fn add_to_cart(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Json(body): Json<AddToCart>,
) -> Result<StatusCode, StatusCode> {
    let qty = body.quantity.unwrap_or(1);
    if qty < 1 {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Product must exist
    products::Entity::find_by_id(body.product_id)
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let existing = cart_items::Entity::find()
        .filter(cart_items::Column::UserId.eq(user_id))
        .filter(cart_items::Column::ProductId.eq(body.product_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match existing {
        Some(item) => {
            let new_qty = item.quantity + qty;
            let mut am: cart_items::ActiveModel = item.into();
            am.quantity = Set(new_qty);
            am.update(&conn)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
        None => {
            cart_items::ActiveModel {
                user_id: Set(user_id),
                product_id: Set(body.product_id),
                quantity: Set(qty),
                ..Default::default()
            }
            .insert(&conn)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
    }

    let product = products::Entity::find_by_id(body.product_id)
    .one(&conn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    if product.seller_id == user_id {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(StatusCode::OK)
}

pub async fn get_cart(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<CartView>, StatusCode> {
    let rows = cart_items::Entity::find()
        .filter(cart_items::Column::UserId.eq(user_id))
        .find_also_related(products::Entity)
        .order_by_asc(cart_items::Column::CreatedAt)
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let ids: Vec<i32> = rows.iter().map(|(item, _)| item.product_id).collect();
    let images = product_images::Entity::find()
        .filter(product_images::Column::ProductId.is_in(ids))
        .order_by_asc(product_images::Column::Id)
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let items: Vec<CartLine> = rows
        .into_iter()
        .filter_map(|(item, product)| {
            let p = product?;
            Some(CartLine {
                product_id: p.id,
                name: p.name,
                price: p.price,
                quantity: item.quantity,
                line_total: p.price * item.quantity as i64,
                image: images
                    .iter()
                    .find(|i| i.product_id == p.id)
                    .map(|i| format!("/uploads/{}", i.filename)),
            })
        })
        .collect();

    let total = items.iter().map(|l| l.line_total).sum();

    Ok(Json(CartView { items, total }))
}
pub async fn update_cart_item(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
    Json(body): Json<UpdateCartItem>,
) -> Result<StatusCode, StatusCode> {
    if body.quantity < 1 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let item = cart_items::Entity::find()
        .filter(cart_items::Column::UserId.eq(user_id))
        .filter(cart_items::Column::ProductId.eq(product_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let mut am: cart_items::ActiveModel = item.into();
    am.quantity = Set(body.quantity);
    am.update(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

pub async fn remove_from_cart(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    let result = cart_items::Entity::delete_many()
        .filter(cart_items::Column::UserId.eq(user_id))
        .filter(cart_items::Column::ProductId.eq(product_id))
        .exec(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if result.rows_affected == 0 {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
