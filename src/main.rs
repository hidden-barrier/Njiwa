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
    email::validate_production_config().expect("invalid production email configuration");
    auth::jwt_secret();
    let conn = state::conn().await;
    let app = routes::app(conn);
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| {
        let port = std::env::var("PORT").unwrap_or_else(|_| "2000".to_string());
        let default_host = if std::env::var_os("PORT").is_some() {
            "0.0.0.0"
        } else {
            "127.0.0.1"
        };
        let host = std::env::var("HOST").unwrap_or_else(|_| default_host.to_string());
        format!("{host}:{port}")
    });
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind API listener to {bind_addr}: {e}"));

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .unwrap();
}
