use laravel::db::{col, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_products", |table| {
            table.id();
            table.foreign_id("order_id").constrained().restrict_on_delete().cascade_on_update();
            table.foreign_id("product_id").constrained().restrict_on_delete().cascade_on_update();
            table.integer("quantity");
            table.check("order_products_quantity_positive", col("quantity").gt(0));
            table.index(["order_id"]);
            table.index(["product_id"]);
        })
        .await
}
