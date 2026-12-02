use laravel::database::migrations::{Migration, Schema};
use laravel::prelude::*;

pub struct CreatePostsTable;

#[async_trait]
impl Migration for CreatePostsTable {
    fn name(&self) -> &'static str {
        "2026_01_01_000000_create_posts_table"
    }

    async fn up(&self, schema: &Schema) -> Result<()> {
        schema
            .create("posts", |table| {
                table.id();
                table.string("title", 255);
                table.text("body");
                table.timestamps();
            })
            .await
    }

    async fn down(&self, schema: &Schema) -> Result<()> {
        schema.drop_if_exists("posts").await
    }
}
