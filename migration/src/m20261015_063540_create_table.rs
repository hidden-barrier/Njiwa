use sea_orm_migration::{prelude::*, schema::*};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261015_063540_create_table"
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    Username,
    Firstname,
    Lastname,
    Phone,
    Email,
    PasswordHash,
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create table for users
// With columns storing user data e.g. username, email, password, phone number
manager
.create_table(
Table::create()
.table(Users::Table)
.if_not_exists()
.col(
    ColumnDef::new(Users::Id)
    .integer()
    .not_null()
    .auto_increment()
    .primary_key(),
)
.col(ColumnDef::new(Users::Username).string().not_null().unique_key())
.col(ColumnDef::new(Users::Firstname).string().not_null())
.col(ColumnDef::new(Users::Lastname).string().not_null())
.col(ColumnDef::new(Users::Phone).string().not_null())
.col(ColumnDef::new(Users::Email).string().not_null().unique_key())
.col(ColumnDef::new(Users::PasswordHash).string().not_null())
.to_owned(),
)
.await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
        .drop_table(Table::drop().table(Users::Table).if_exists().to_owned())
        .await
    }
}
