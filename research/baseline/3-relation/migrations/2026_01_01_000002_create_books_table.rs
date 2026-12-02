use laravel::prelude::*;

pub struct CreateBooksTable;

#[async_trait]
impl Migration for CreateBooksTable {
    async fn up(&self, schema: &Schema) -> Result<()> {
        schema
            .create("books", |table| {
                table.id();
                table.foreign_id("author_id").constrained("authors").cascade_on_delete();
                table.string("title");
                table.timestamps();
            })
            .await
    }

    async fn down(&self, schema: &Schema) -> Result<()> {
        schema.drop_if_exists("books").await
    }
}
