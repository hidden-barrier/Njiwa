use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261027_105332_create_product_images"
    }
}

#[derive(DeriveIden)]
enum Products {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum ProductImages {
    Table,
    Id,
    ProductId,
    Filename,
    CreatedAt,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .create_table(
            Table::create()
            .table(ProductImages::Table)
            .if_not_exists()
            .col(
                ColumnDef::new(ProductImages::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
            )
            .col(ColumnDef::new(ProductImages::ProductId).integer().not_null())
            .col(ColumnDef::new(ProductImages::Filename).string().not_null())
            .col(
                ColumnDef::new(ProductImages::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
            )
            .foreign_key(
                ForeignKey::create()
                .name("fk_product_images_product_id")
                .from(ProductImages::Table, ProductImages::ProductId)
                .to(Products::Table, Products::Id)
                .on_delete(ForeignKeyAction::Cascade),
            )
            .to_owned(),
        )
        .await
        
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .drop_table(Table::drop().table(ProductImages::Table).if_exists().to_owned())
        .await
    }
}
