use sea_orm::{Database, DatabaseConnection};

pub async fn conn() -> DatabaseConnection {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
    Database::connect(url).await.unwrap()
}
