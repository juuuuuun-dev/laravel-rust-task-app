use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title");
            table.text("description").nullable();
            table.boolean("completed").default(false);
            table.timestamps();
        })
        .await
}
