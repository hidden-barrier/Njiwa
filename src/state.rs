use sea_orm::{Database, Databaseconnection};

pub async fn conn() -> Databaseconnection {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
    let conn = Database::connect(url).await.unwrap();
}
