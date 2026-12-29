use laravel::db::{col, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name");
            table.decimal("price", 10, 2);
            table.string("image");
            table.foreign_id("category_id").constrained().restrict_on_delete().cascade_on_update();
            table.boolean("available").default(true);
            table.text("unavailable_reason").nullable();
            table.integer("stock").nullable();
            table.check("products_price_positive", col("price").gt(0));
            table.index(["category_id"]);
            table.index(["name"]);
        })
        .await
}
