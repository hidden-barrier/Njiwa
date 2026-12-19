pub use sea_orm_migration::prelude::*;

mod m20261015_063540_create_table;
mod m20261027_081633_add_role_to_users;
mod m20261027_084546_create_products;
mod m20261027_105332_create_product_images;
mod m20261027_135502_create_cart_items;
mod m20261028_065651_create_orders;
mod m20261028_095907_create_payments;
mod m20261105_112918_rename_admin_to_seller;
mod m20261105_120245_marketplace_payments;
mod m20261206_133612_chat;
mod m20261206_143702_read_markers;
mod m20261208_090000_pending_signups;
mod m20261212_000000_password_reset_tokens;
mod m20261212_010000_add_token_version;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261015_063540_create_table::Migration),
            Box::new(m20261027_081633_add_role_to_users::Migration),
            Box::new(m20261027_084546_create_products::Migration),
            Box::new(m20261027_105332_create_product_images::Migration),
            Box::new(m20261027_135502_create_cart_items::Migration),
            Box::new(m20261028_065651_create_orders::Migration),
            Box::new(m20261028_095907_create_payments::Migration),
            Box::new(m20261105_112918_rename_admin_to_seller::Migration),
            Box::new(m20261105_120245_marketplace_payments::Migration),
            Box::new(m20261206_133612_chat::Migration),
            Box::new(m20261206_143702_read_markers::Migration),
            Box::new(m20261208_090000_pending_signups::Migration),
            Box::new(m20261212_000000_password_reset_tokens::Migration),
            Box::new(m20261212_010000_add_token_version::Migration),
        ]
    }
}
