use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.rename_column("password", "password_hash");
            table.string("role").default("COCINA");
            table.boolean("active").default(true);
            table.drop_column("email_verified_at");
            table.drop_column("remember_token");
        })
        .await?;

    tx.schema()
        .alter("sessions", |table| {
            table.foreign(["user_id"]).references("users", ["id"]).cascade_on_delete();
            table.timestamp("expires_at").nullable();
            table.timestamp("created_at").nullable();
        })
        .await
}
