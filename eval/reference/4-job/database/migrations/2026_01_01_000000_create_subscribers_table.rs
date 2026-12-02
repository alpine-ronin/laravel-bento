use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subscribers", |table| {
            table.id();
            table.string("email").unique();
            table.timestamp("welcomed_at").nullable();
            table.timestamps();
        })
        .await
}
