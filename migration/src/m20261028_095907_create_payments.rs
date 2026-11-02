use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261028_095907_create_payments"
    }
}

#[derive(DeriveIden)]
enum Orders {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum Payments {
    Table, 
    Id, 
    OrderId,
    Provider,
    Phone,
    Amount,
    Status,
    Reference,
    ProviderRef,
    CreatedAt,
    UpdatedAt,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .create_table(
            Table::create()
            .table(Payments::Table)
            .if_not_exists()
            .col(
                ColumnDef::new(Payments::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
            )
            .col(ColumnDef::new(Payments::OrderId).integer().not_null())
            .col(ColumnDef::new(Payments::Provider).string().not_null())
            .col(ColumnDef::new(Payments::Phone).string().not_null())
            .col(ColumnDef::new(Payments::Amount).big_integer().not_null())
            .col(
                ColumnDef::new(Payments::Status)
                .string()
                .not_null()
                .default("pending"),
            )
            .col(
                ColumnDef::new(Payments::Reference)
                .string()
                .not_null()
                .unique_key(),
            )
            .col(ColumnDef::new(Payments::ProviderRef).string())
            .col(
                ColumnDef::new(Payments::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
            )
            .col(
                ColumnDef::new(Payments::UpdatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
            )
            .foreign_key(
                ForeignKey::create()
                .name("fk_payments_order_id")
                .from(Payments::Table, Payments::OrderId)
                .to(Orders::Table, Orders::Id)
                .on_delete(ForeignKeyAction::Cascade),
            )
            .to_owned(),
        )
        .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .drop_table(Table::drop().table(Payments::Table).if_exists().to_owned())
        .await
    }
}
