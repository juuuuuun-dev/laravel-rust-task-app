use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("trusted_devices", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("token_hash").unique();
            table.string("name");
            table.timestamp("last_used_at");
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await
}
