use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("icon").nullable();
            table.boolean("active").default(true);
            table.integer("sort_order").default(0);
            table.index(["active", "sort_order"]);
        })
        .await
}
