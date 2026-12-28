use laravel::console::{Console, clap};
use laravel::model::update;
use laravel::prelude::*;
use laravel::process;

use crate::models::Post;

/// Archive old posts.
#[derive(clap::Parser)]
#[command(name = "posts:archive")]
pub struct ArchivePosts {
    /// Archive the posts published more than this many days ago.
    #[arg(long, default_value_t = 365)]
    days: u32,
}

#[laravel::console::command]
impl ArchivePosts {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let limit = laravel::now() - (i64::from(self.days) * 24).hours();
        let ids: Vec<i64> = Post::query()
            .filter(Post::published_at.lt(limit) & Post::archived_at.is_null())
            .pluck(Post::id)
            .await?;
        if ids.is_empty() {
            console.info("Nothing to archive.");
            return Ok(());
        }

        let mut export = vec!["scripts/export-posts.sh".to_string()];
        export.extend(ids.iter().map(ToString::to_string));
        process::run(export).await?.ensure_successful()?;

        update!(Post::query().filter(Post::id.is_in(&ids)) { archived_at: laravel::now() }).await?;
        console.success(format!("{} posts archived.", ids.len()));

        Ok(())
    }
}
