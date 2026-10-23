mod entities;
mod handlers;
mod models;
mod routes;
mod state;

#[tokio::main]
async fn main() {
    let conn = state::conn().await;
    let app = routes::app();
    let listener =tokio::net::TcpListener::bind("127.0.0.1:2000")
    .await
    .unwrap();

    axum::serve(listener, app).await.unwrap();
}

