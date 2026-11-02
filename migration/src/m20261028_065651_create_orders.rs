use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261028_065651_create_orders"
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
enum Orders {
    Table,
    Id,
    UserId,
    Total,
    Status,
    CreatedAt,
}

#[derive(DeriveIden)]
enum OrderItems {
    Table,
    Id,
    OrderId,
    ProductId,
    Name,
    UnitPrice,
    Quantity,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .create_table(
            Table::create()
            .table(Orders::Table)
            .if_not_exists()
            .col(
                ColumnDef::new(Orders::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
            )
            .col(ColumnDef::new(Orders::UserId).integer().not_null())
            .col(ColumnDef::new(Orders::Total).big_integer().not_null())
            .col(
                ColumnDef::new(Orders::Status)
                .string()
                .not_null()
                .default("pending"),
            )
            .col(
                ColumnDef::new(Orders::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
            )
            .foreign_key(
                ForeignKey::create()
                .name("fk_orders_user_id")
                .from(Orders::Table, Orders::UserId)
                .to(Users::Table, Users::Id)
                .on_delete(ForeignKeyAction::Cascade),
            )
            .to_owned(),
        )
        .await?;

    manager
    .create_table(
        Table::create()
        .table(OrderItems::Table)
        .if_not_exists()
        .col(
            ColumnDef::new(OrderItems::Id)
            .integer()
            .not_null()
            .auto_increment()
            .primary_key(),
        )
        .col(ColumnDef::new(OrderItems::OrderId).integer().not_null())
        .col(ColumnDef::new(OrderItems::ProductId).integer())// Look out
        .col(ColumnDef::new(OrderItems::Name).string().not_null())
        .col(ColumnDef::new(OrderItems::UnitPrice).big_integer().not_null())
        .col(ColumnDef::new(OrderItems::Quantity).integer().not_null())
        .foreign_key(
            ForeignKey::create()
            .name("fk_order_items_order_id")
            .from(OrderItems::Table, OrderItems::OrderId)
            .to(Orders::Table, Orders::Id)
            .on_delete(ForeignKeyAction::Cascade),
        )
        .foreign_key(
            ForeignKey::create()
            .name("fk_order_items_product_id")
            .from(OrderItems::Table, OrderItems::ProductId)
            .to(Products::Table, Products::Id)
            .on_delete(ForeignKeyAction::SetNull),
        )
        .to_owned(),
    )
    .await 
        
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .drop_table(Table::drop().table(OrderItems::Table).if_exists().to_owned())
        .await?;
        manager
        .drop_table(Table::drop().table(Orders::Table).if_exists().to_owned())
        .await
        
    }
}
