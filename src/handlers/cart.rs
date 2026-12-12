use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection,
    EntityTrait, QueryFilter, QueryOrder,
};
use std::collections::HashMap;

use crate::auth::AuthUser;
use crate::entities::{cart_items, conversations, product_images, products};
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

    // product must exist
    let product = products::Entity::find_by_id(body.product_id)
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // refuse your own product BEFORE touching the cart
    if product.seller_id == user_id {
        return Err(StatusCode::FORBIDDEN);
    }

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
    let deals = load_deals(&conn, user_id, ids.clone()).await?;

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
            let price = deal_price(p.price, deals.get(&p.id).copied());
            Some(CartLine {
                product_id: p.id,
                name: p.name,
                list_price: p.price,
                price,
                negotiated: price < p.price,
                quantity: item.quantity,
                line_total: price * item.quantity as i64,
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
// price per unit this buyer pays: the agreed price, but never above the current listed price
pub fn deal_price(list: i64, agreed: Option<i64>) -> i64 {
    match agreed {
        Some(a) if a < list => a,
        _ => list,
    }
}

// agreed prices this buyer holds for these products, keyed by product id
pub async fn load_deals<C: ConnectionTrait>(
    conn: &C,
    buyer_id: i32,
    product_ids: Vec<i32>,
) -> Result<HashMap<i32, i64>, StatusCode> {
    Ok(conversations::Entity::find()
        .filter(conversations::Column::BuyerId.eq(buyer_id))
        .filter(conversations::Column::ProductId.is_in(product_ids))
        .filter(conversations::Column::AgreedPrice.is_not_null())
        .all(conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .filter_map(|c| c.agreed_price.map(|a| (c.product_id, a)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::deal_price;

    #[test]
    fn agreed_price_below_list_is_used() {
        assert_eq!(deal_price(18_000, Some(17_000)), 17_000);
    }

    #[test]
    fn agreed_price_at_or_above_list_is_ignored() {
        assert_eq!(deal_price(18_000, Some(18_000)), 18_000);
        assert_eq!(deal_price(18_000, Some(19_000)), 18_000);
    }

    #[test]
    fn no_agreed_price_uses_list_price() {
        assert_eq!(deal_price(18_000, None), 18_000);
    }
}
