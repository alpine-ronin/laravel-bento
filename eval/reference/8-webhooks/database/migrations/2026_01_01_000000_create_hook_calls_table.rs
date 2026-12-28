use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("hook_calls", |table| {
            table.id();
            table.string("method");
            table.text("path");
            table.text("body");
            table.timestamps();
        })
        .await
}
