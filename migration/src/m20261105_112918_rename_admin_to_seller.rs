use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261105_112918_rename_admin_to_seller"
    }
}
#[derive(DeriveIden)]
enum Products {
    Table,
    AdminId,
    SellerId,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .alter_table(
            Table::alter()
            .table(Products::Table)
            .rename_column(Products::AdminId, Products::SellerId)
            .to_owned(),
        )
        .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .alter_table(
            Table::alter()
            .table(Products::Table)
            .rename_column(Products::SellerId, Products::AdminId)
            .to_owned(),
        )
        .await
    }
}
