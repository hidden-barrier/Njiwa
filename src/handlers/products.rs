use axum::{
    Json,
    extract::{Multipart, Path, Query, State, multipart},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait,
    QueryFilter, QueryOrder, QuerySelect,
};
use uuid::Uuid;

use crate::entities::{product_images, products};
use crate::models::{CreateProduct, ProductCreated, ProductSearch, ProductView};
use crate::{auth::AdminUser, models::ImageUploaded};

pub async fn create_product(
    AdminUser(admin_id): AdminUser,
    State(conn): State<DatabaseConnection>,
    Json(p): Json<CreateProduct>,
) -> Result<(StatusCode, Json<ProductCreated>), StatusCode> {
    if p.name.trim().is_empty() || p.price < 0 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let new_product = products::ActiveModel {
        admin_id: Set(admin_id),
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
    AdminUser(admin_id): AdminUser,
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

    if product.admin_id != admin_id {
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
                .add(products::Column::Name.contains(q))
                .add(products::Column::Description.contains(q)),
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
