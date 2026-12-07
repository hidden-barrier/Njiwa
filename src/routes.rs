use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{post, put, get},
    http::{header::{AUTHORIZATION, CONTENT_TYPE}, Method},
};
use sea_orm::DatabaseConnection;
use tower_http::services::ServeDir;
use tower_http::cors::{Any, CorsLayer};

use crate::handlers::cart::{add_to_cart, get_cart, remove_from_cart, update_cart_item};
use crate::handlers::products::{
    create_product, delete_product, my_products, search_products, update_product, upload_image, get_product,
};
use crate::handlers::users::{login, signup};
use crate::handlers::orders::{
    cancel_order, checkout, list_orders, seller_orders, set_order_status,
};
use crate::handlers::chat::{get_chat, list_chats, send_message, start_chat, unread_count, make_offer, decide_offer};

pub fn app(conn: DatabaseConnection) -> Router {
    let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
    .allow_headers([AUTHORIZATION, CONTENT_TYPE]);
    Router::new()
        .route("/login", post(login))
        .route("/signup", post(signup))
        .route("/products", post(create_product).get(search_products))
        .route(
            "/products/{id}/images",
            post(upload_image).layer(DefaultBodyLimit::max(5 * 1024 * 1024)),
        )
        .route("/cart", post(add_to_cart).get(get_cart))
        .route(
            "/cart/{product_id}",
            put(update_cart_item).delete(remove_from_cart),
        )
        .route("/products/{id}", get(get_product).put(update_product).delete(delete_product))
        .route("/seller/products", get(my_products))
        .route("/checkout", post(checkout))
        .route("/orders", get(list_orders))
        .route("/orders/{id}/cancel", post(cancel_order))
        .route("/seller/orders", get(seller_orders))
        .route("/seller/orders/{id}", put(set_order_status))
        .route("/products/{id}/chat", post(start_chat))
        .route("/chats", get(list_chats))
        .route("/chats/{id}", get(get_chat))
        .route("/chats/{id}/messages", post(send_message))
        .route("/chats/unread", get(unread_count))
        .route("/chats/{id}/offers", post(make_offer))
        .route("/chats/{id}/offers/{message_id}", put(decide_offer))
        .nest_service("/uploads", ServeDir::new("uploads"))
        .with_state(conn)
        .layer(cors)
}