use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("books", |table| {
            table.id();
            table.foreign_id("author_id").constrained().cascade_on_delete();
            table.string("title");
            table.timestamps();
        })
        .await
}
