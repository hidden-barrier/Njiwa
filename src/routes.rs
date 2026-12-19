use axum::{
    Router,
    body::Body,
    extract::DefaultBodyLimit,
    http::{
        HeaderValue, Method, Request, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
    middleware::{self, Next},
    response::Response,
    routing::{get, post, put},
};
use sea_orm::DatabaseConnection;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use crate::handlers::cart::{add_to_cart, get_cart, remove_from_cart, update_cart_item};
use crate::handlers::chat::{
    decide_offer, get_chat, list_chats, make_offer, send_message, start_chat, unread_count,
};
use crate::handlers::orders::{
    cancel_order, checkout, list_orders, pending_sales_count, seller_orders, set_order_status,
};
use crate::handlers::products::{
    create_product, delete_product, get_product, my_products, search_products, update_product,
    upload_image,
};
use crate::handlers::users::{
    login, request_password_reset, reset_password, signup, verify_signup,
};

async fn security_headers(request: Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    response
}

async fn health() -> StatusCode {
    StatusCode::NO_CONTENT
}

pub fn app(conn: DatabaseConnection) -> Router {
    let site_origin =
        std::env::var("SITE_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let site_origin =
        HeaderValue::from_str(&site_origin).expect("SITE_ORIGIN must be a valid HTTP header value");
    let cors = CorsLayer::new()
        .allow_origin(site_origin)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE]);
    Router::new()
        .route("/healthz", get(health))
        .route("/login", post(login))
        .route("/signup", post(signup))
        .route("/signup/verify", post(verify_signup))
        .route("/password/forgot", post(request_password_reset))
        .route("/password/reset", post(reset_password))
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
        .route(
            "/products/{id}",
            get(get_product).put(update_product).delete(delete_product),
        )
        .route("/seller/products", get(my_products))
        .route("/checkout", post(checkout))
        .route("/orders", get(list_orders))
        .route("/orders/{id}/cancel", post(cancel_order))
        .route("/seller/orders", get(seller_orders))
        .route("/seller/orders/pending-count", get(pending_sales_count))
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
        .layer(middleware::from_fn(security_headers))
}
