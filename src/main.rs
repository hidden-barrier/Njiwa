#[allow(dead_code)]
mod airtel;
mod auth;
mod email;
#[allow(unused_imports)]
mod entities;
mod handlers;
mod models;
mod rate_limit;
mod routes;
mod state;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    auth::jwt_secret();
    let conn = state::conn().await;
    let app = routes::app(conn);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:2000")
        .await
        .unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .unwrap();
}
