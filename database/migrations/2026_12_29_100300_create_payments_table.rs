use laravel::db::{col, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payments", |table| {
            table.id();
            table.string("reference").unique();
            table.decimal("amount", 10, 2);
            table.string("method");
            table.string("status").default("PENDING");
            table.timestamp("created_at").use_current();
            table.timestamp("paid_at").nullable();
            table.timestamp("expires_at");
            table.check("payments_amount_positive", col("amount").gt(0));
        })
        .await
}
