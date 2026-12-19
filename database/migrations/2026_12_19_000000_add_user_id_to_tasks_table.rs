use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Existing tasks have no owner, and the new column is NOT NULL.
    tx.query("DELETE FROM tasks").statement().await?;

    tx.schema()
        .alter("tasks", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.index(["user_id", "id"]);
        })
        .await
}
