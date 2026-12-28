mod archive_posts;
mod inspire;

pub use archive_posts::ArchivePosts;
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("posts:archive").daily_at("02:30");
}
