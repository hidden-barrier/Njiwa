use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261027_084546_create_products"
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
    AdminId,
    Name,
    Description,
    Price,
    CreatedAt,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .create_table(
            Table::create()
            .table(Products::Table)
            .if_not_exists()
            .col(
                ColumnDef::new(Products::Id)
                .integer()
                .not_null()
                .auto_increment()
                .primary_key(),
            )
            .col(ColumnDef::new(Products::AdminId).integer().not_null())
            .col(ColumnDef::new(Products::Name).string().not_null())
            .col(ColumnDef::new(Products::Description).text())
            .col(ColumnDef::new(Products::Price).big_integer().not_null())
            .col(
                ColumnDef::new(Products::CreatedAt)
                .timestamp_with_time_zone()
                .not_null()
                .default(Expr::current_timestamp()),
            )
            .foreign_key(
                ForeignKey::create()
                .name("fk_produtcts_admin_id")
                .from(Products::Table, Products::AdminId)
                .to(Users::Table, Users::Id)
                .on_delete(ForeignKeyAction::Cascade),
            )
            .to_owned(),
        )
        .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .drop_table(Table::drop().table(Products::Table).if_exists().to_owned())
        .await
    }
}
