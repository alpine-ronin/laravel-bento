use laravel::prelude::*;

pub struct CreateAuthorsTable;

#[async_trait]
impl Migration for CreateAuthorsTable {
    async fn up(&self, schema: &Schema) -> Result<()> {
        schema
            .create("authors", |table| {
                table.id();
                table.string("name");
                table.timestamps();
            })
            .await
    }

    async fn down(&self, schema: &Schema) -> Result<()> {
        schema.drop_if_exists("authors").await
    }
}
