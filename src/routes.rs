use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{post, put, get},
};
use sea_orm::DatabaseConnection;
use tower_http::services::ServeDir;

use crate::handlers::cart::{add_to_cart, get_cart, remove_from_cart, update_cart_item};
use crate::handlers::products::{create_product, search_products, upload_image};
use crate::handlers::users::{login, signup};
use crate::handlers::orders::{checkout, list_orders, get_order};
use crate::handlers::payments::pay_order;

pub fn app(conn: DatabaseConnection) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/signup", post(signup))
        .route("/products", post(create_product).get(search_products))
        .route(
            "/products/{id}/images",
            post(upload_image).layer(DefaultBodyLimit::max(5 * 1024 * 1024)),
        )
        .nest_service("/uploads", ServeDir::new("uploads"))
        .route("/cart", post(add_to_cart).get(get_cart))
        .route(
            "/cart/{product_id}",
            put(update_cart_item).delete(remove_from_cart),
        )
        .route("/checkout", post(checkout))
        .route("/orders", get(list_orders))
        .route("/orders/{id}", get(get_order))
        .route("/orders/{id}/pay", post(pay_order))
        .with_state(conn)
}