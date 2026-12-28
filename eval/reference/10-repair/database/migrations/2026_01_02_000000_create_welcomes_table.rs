use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("welcomes", |table| {
            table.id();
            table.foreign_id("subscriber_id").constrained().cascade_on_delete();
            table.timestamp("sent_at");
            table.timestamps();
        })
        .await
}
