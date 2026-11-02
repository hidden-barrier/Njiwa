use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261027_135502_create_cart_items"
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum Products {
    Table, 
    Id,
}

#[derive(DeriveIden)]
enum CartItems {
    Table,
    Id,
    UserId,
    ProductId,
    Quantity,
    CreatedAt,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .create_table(
            Table::create()
            .table(CartItems::Table)
            .if_not_exists()
            .col(
                ColumnDef::new(CartItems::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
            )
            .col(ColumnDef::new(CartItems::UserId).integer().not_null())
            .col(ColumnDef::new(CartItems::ProductId).integer().not_null())
            .col(
                ColumnDef::new(CartItems::Quantity)
                .integer()
                .not_null()
                .default(1),
            )
            .col(
                ColumnDef::new(CartItems::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
            )
            .foreign_key(
                ForeignKey::create()
                .name("fk_cart_items_user_id")
                .from(CartItems::Table, CartItems::UserId)
                .to(Users::Table, Users::Id)
                .on_delete(ForeignKeyAction::Cascade),
            )
            .foreign_key(
                ForeignKey::create()
                .name("fk_cart_items_product_id")
                .from(CartItems::Table, CartItems::ProductId)
                .to(Products::Table, Products::Id)
                .on_delete(ForeignKeyAction::Cascade),
            )
            .index(
                Index::create()
                .name("idx_cart_items_user_products")
                .col(CartItems::UserId)
                .col(CartItems::ProductId)
                .unique(),
            )
            .to_owned(),
        )
        .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .drop_table(Table::drop().table(CartItems::Table).if_exists().to_owned())
        .await
    }
}
