use axum::{
    Json,
    extract::{Multipart, Path, Query, State},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait,
    QueryFilter, QueryOrder, QuerySelect,
};
use uuid::Uuid;

use crate::entities::{product_images, products, users};
use crate::models::{CreateProduct, ProductCreated, ProductDetail, ProductSearch, ProductView};
use crate::{auth::AuthUser, models::ImageUploaded};

pub async fn create_product(
    AuthUser(seller_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Json(p): Json<CreateProduct>,
) -> Result<(StatusCode, Json<ProductCreated>), StatusCode> {
    if p.name.trim().is_empty() || p.price < 0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let new_product = products::ActiveModel {
        seller_id: Set(seller_id),
        name: Set(p.name),
        description: Set(p.description),
        price: Set(p.price),
        ..Default::default()
    };

    let saved = new_product
        .insert(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(ProductCreated { id: saved.id })))
}
pub async fn upload_image(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<ImageUploaded>), StatusCode> {
    // Product must exist and belong to this admin
    let product = products::Entity::find_by_id(product_id)
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    if product.seller_id != user_id {
        return Err(StatusCode::FORBIDDEN);
    }

    let field = multipart
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Pick the extension from the content type, never from the client's filename
    let ext = match field.content_type() {
        Some("image/jpeg") => "jpg",
        Some("image/png") => "png",
        Some("image/webp") => "webp",
        _ => return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE),
    };

    let bytes = field.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?;

    let filename = format!("{}.{}", Uuid::new_v4(), ext);
    tokio::fs::create_dir_all("uploads")
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tokio::fs::write(format!("uploads/{filename}"), &bytes)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let saved = product_images::ActiveModel {
        product_id: Set(product_id),
        filename: Set(filename.clone()),
        ..Default::default()
    }
    .insert(&conn)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((
        StatusCode::CREATED,
        Json(ImageUploaded {
            id: saved.id,
            filename,
        }),
    ))
}

pub async fn search_products(
    State(conn): State<DatabaseConnection>,
    Query(params): Query<ProductSearch>,
) -> Result<Json<Vec<ProductView>>, StatusCode> {
    let mut query = products::Entity::find();

    if let Some(q) = params.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        query = query.filter(
            Condition::any()
                .add(products::Column::Name.ilike(format!("%{}%", q)))
                .add(products::Column::Description.ilike(format!("%{}%", q))),
        );
    }

    let found = query
        .order_by_desc(products::Column::CreatedAt)
        .limit(params.limit.unwrap_or(20).min(100))
        .offset(params.offset.unwrap_or(0))
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // One extra query for all images of the matched products
    let ids: Vec<i32> = found.iter().map(|p| p.id).collect();
    let images = product_images::Entity::find()
        .filter(product_images::Column::ProductId.is_in(ids))
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = found
        .into_iter()
        .map(|p| ProductView {
            images: images
                .iter()
                .filter(|i| i.product_id == p.id)
                .map(|i| format!("/uploads/{}", i.filename))
                .collect(),
            id: p.id,
            name: p.name,
            description: p.description,
            price: p.price,
        })
        .collect();

    Ok(Json(result))
}
// attach image paths to a list of products
async fn with_images(
    conn: &DatabaseConnection,
    found: Vec<products::Model>,
) -> Result<Vec<ProductView>, StatusCode> {
    let ids: Vec<i32> = found.iter().map(|p| p.id).collect();
    let images = product_images::Entity::find()
        .filter(product_images::Column::ProductId.is_in(ids))
        .order_by_asc(product_images::Column::Id)
        .all(conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(found
        .into_iter()
        .map(|p| ProductView {
            images: images
                .iter()
                .filter(|i| i.product_id == p.id)
                .map(|i| format!("/uploads/{}", i.filename))
                .collect(),
            id: p.id,
            name: p.name,
            description: p.description,
            price: p.price,
        })
        .collect())
}

pub async fn my_products(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
) -> Result<Json<Vec<ProductView>>, StatusCode> {
    let found = products::Entity::find()
        .filter(products::Column::SellerId.eq(user_id))
        .order_by_desc(products::Column::CreatedAt)
        .order_by_desc(products::Column::Id)
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(with_images(&conn, found).await?))
}

pub async fn update_product(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
    Json(p): Json<CreateProduct>,
) -> Result<StatusCode, StatusCode> {
    if p.name.trim().is_empty() || p.price < 0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let product = products::Entity::find_by_id(product_id)
        .filter(products::Column::SellerId.eq(user_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let mut am: products::ActiveModel = product.into();
    am.name = Set(p.name.trim().to_string());
    am.description = Set(p.description);
    am.price = Set(p.price);
    am.update(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

pub async fn delete_product(
    AuthUser(user_id): AuthUser,
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
) -> Result<StatusCode, StatusCode> {
    let product = products::Entity::find_by_id(product_id)
        .filter(products::Column::SellerId.eq(user_id))
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // grab the filenames first, the rows disappear with the product (cascade)
    let files = product_images::Entity::find()
        .filter(product_images::Column::ProductId.eq(product.id))
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    products::Entity::delete_by_id(product.id)
        .exec(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    for f in files {
        let _ = tokio::fs::remove_file(format!("uploads/{}", f.filename)).await;
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_product(
    State(conn): State<DatabaseConnection>,
    Path(product_id): Path<i32>,
) -> Result<Json<ProductDetail>, StatusCode> {
    let product = products::Entity::find_by_id(product_id)
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let seller = users::Entity::find_by_id(product.seller_id)
        .one(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    let images = product_images::Entity::find()
        .filter(product_images::Column::ProductId.eq(product.id))
        .order_by_asc(product_images::Column::Id)
        .all(&conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|i| format!("/uploads/{}", i.filename))
        .collect();

    Ok(Json(ProductDetail {
        id: product.id,
        name: product.name,
        description: product.description,
        price: product.price,
        images,
        seller_name: seller.username,
    }))
}
