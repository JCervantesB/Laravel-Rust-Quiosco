use laravel::db::{col, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.string("name");
            table.decimal("total", 10, 2);
            table.timestamp("date").use_current();
            table.boolean("status").default(false);
            table.timestamp("order_ready_at").nullable();
            table.timestamp("delivered_at").nullable();
            table.string("ticket_number").length(9);
            table.date("service_day");
            table.foreign_id("payment_id").unique().constrained().restrict_on_delete();
            table.unique(["service_day", "ticket_number"]);
            table.index(["status", "order_ready_at"]);
            table.index(["delivered_at"]);
            table.check("orders_total_non_negative", col("total").ge(0));
        })
        .await
}
