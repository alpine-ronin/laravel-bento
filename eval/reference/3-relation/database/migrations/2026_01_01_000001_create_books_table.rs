use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.foreign_id("author_id").constrained().cascade_on_delete();
            table.string("title");
            table.timestamps();
        })
        .await
}
