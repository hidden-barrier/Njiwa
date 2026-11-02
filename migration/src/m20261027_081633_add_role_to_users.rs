use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261027_081633_add_role_to_users"
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Role,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
       manager
       .alter_table(
        Table::alter()
        .table(Users::Table)
        .add_column(
            ColumnDef::new(Users::Role)
            .string()
            .not_null()
            .default("buyer"),
        )
        .to_owned(),
       )
       .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .alter_table(
            Table::alter()
            .table(Users::Table)
            .drop_column(Users::Role)
            .to_owned(),
        )
        .await
    }
}
