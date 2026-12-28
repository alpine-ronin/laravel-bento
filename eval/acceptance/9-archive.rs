
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::time::ToSpan;

/// A directory of its own for each test: the database, which the compiled binary opens too, and the exports.
fn new_directory() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let name = format!("bento-archive-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let directory = std::env::temp_dir().join(name);
    std::fs::create_dir_all(directory.join("exports")).expect("create the test's directory");
    directory
}

/// The app on a real database file, without the test transaction: another process has to see the rows.
fn with_shared_database() -> Application {
    let url = format!("sqlite://{}/database.sqlite?mode=rwc", new_directory().display());
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "testing"), ("CACHE_STORE", "memory"), ("SESSION_DRIVER", "memory")])
        .with_env("DATABASE_URL", &url)
        .create()
}

/// The application's binary, run from the command line against the database of the current test.
struct Cli {
    directory: PathBuf,
}

impl Cli {
    /// Finds the test's directory through its database connection, then migrates the database.
    async fn new() -> Self {
        let rows = db::query!("SELECT file FROM pragma_database_list WHERE name = 'main'").select().await;
        let file: String = rows.expect("read the database's path")[0].try_get("file").unwrap();
        let cli = Self { directory: PathBuf::from(file).parent().unwrap().to_path_buf() };
        let migrated = cli.run(&["migrate", "--force"]);
        assert!(migrated.status.success(), "migrate failed: {}", text(&migrated));
        cli
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_exporting_to("exports", args)
    }

    fn run_exporting_to(&self, exports: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_laravel-rust-skeleton"))
            .args(args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("APP_ENV", "testing")
            .env("DATABASE_URL", format!("sqlite://{}/database.sqlite?mode=rwc", self.directory.display()))
            .env("EXPORT_DIR", self.directory.join(exports))
            .output()
            .expect("run the application's binary")
    }

    /// The ids that the script received, in order; none when it was not run.
    fn exported(&self) -> Vec<i64> {
        let ids = std::fs::read_to_string(self.directory.join("exports/posts.txt")).unwrap_or_default();
        let mut ids: Vec<i64> = ids.lines().map(|id| id.parse().expect("one id per argument")).collect();
        ids.sort_unstable();
        ids
    }
}

impl Drop for Cli {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn text(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

/// Insert a post published `days` days ago (a draft without `days`).
async fn post(tag: &str, days: Option<i32>, archived: bool) -> i64 {
    let id = insert_row("posts", tag, &[("published_at", Value::Null), ("archived_at", Value::Null)]).await;
    let mut values = Values::new();
    if let Some(days) = days {
        values = values.set("published_at", laravel::now() - (days * 24).hours());
    }
    if archived {
        values = values.set("archived_at", laravel::now() - 48.hours());
    }
    if days.is_some() || archived {
        db::table("posts").filter(db::col("id").eq(id)).update(values).await.expect("date the post");
    }
    id
}

async fn archived() -> Vec<i64> {
    let rows = db::query!("SELECT id FROM posts WHERE archived_at IS NOT NULL ORDER BY id").select().await;
    rows.expect("read the posts").iter().map(|row| row.try_get("id").unwrap()).collect()
}

#[laravel::test(app = with_shared_database)]
async fn old_posts_are_archived(_app: Application) {
    let cli = Cli::new().await;
    let old = [post("old", Some(400), false).await, post("older", Some(900), false).await];
    post("recent", Some(300), false).await;
    let output = cli.run(&["posts:archive"]);
    assert!(output.status.success(), "posts:archive failed: {}", text(&output));
    assert_eq!(archived().await, old);
}

#[laravel::test(app = with_shared_database)]
async fn the_limit_can_be_changed(_app: Application) {
    let cli = Cli::new().await;
    let old = post("old", Some(40), false).await;
    post("recent", Some(20), false).await;
    let output = cli.run(&["posts:archive", "--days=30"]);
    assert!(output.status.success(), "posts:archive --days=30 failed: {}", text(&output));
    assert_eq!(archived().await, [old]);
}

#[laravel::test(app = with_shared_database)]
async fn drafts_and_archived_posts_stay_as_they_are(_app: Application) {
    let cli = Cli::new().await;
    let old = post("old", Some(400), false).await;
    let done = post("done", Some(800), true).await;
    post("draft", None, false).await;
    let read = async || {
        let rows = db::query!("SELECT CAST(archived_at AS TEXT) AS at FROM posts WHERE id = {done}").select().await;
        rows.expect("read the archived post")[0].try_get::<String>("at").unwrap()
    };
    let before = read().await;
    let output = cli.run(&["posts:archive"]);
    assert!(output.status.success(), "posts:archive failed: {}", text(&output));
    assert_eq!(archived().await, [old, done]);
    assert_eq!(read().await, before, "the date of an archived post changed");
    assert_eq!(cli.exported(), [old], "only the posts to archive are exported");
}

#[laravel::test(app = with_shared_database)]
async fn the_script_receives_the_ids(_app: Application) {
    let cli = Cli::new().await;
    let old = [
        post("a", Some(400), false).await,
        post("b", Some(500), false).await,
        post("c", Some(600), false).await,
    ];
    let output = cli.run(&["posts:archive"]);
    assert!(output.status.success(), "posts:archive failed: {}", text(&output));
    assert_eq!(cli.exported(), old);
}

#[laravel::test(app = with_shared_database)]
async fn a_failed_export_fails_the_command(_app: Application) {
    let cli = Cli::new().await;
    post("old", Some(400), false).await;
    let output = cli.run_exporting_to("missing", &["posts:archive"]);
    assert_eq!(archived().await, [0_i64; 0], "posts were marked although the export failed");
    assert!(!output.status.success(), "the command succeeded although the export failed: {}", text(&output));
    // The failure is the export's: with a directory to write to, the same command works.
    let output = cli.run(&["posts:archive"]);
    assert!(output.status.success(), "posts:archive failed: {}", text(&output));
}

#[laravel::test(app = with_shared_database)]
async fn nothing_to_archive_is_a_success(_app: Application) {
    let cli = Cli::new().await;
    post("recent", Some(10), false).await;
    let output = cli.run_exporting_to("missing", &["posts:archive"]);
    assert!(output.status.success(), "the script was run, or the command failed: {}", text(&output));
    assert_eq!(archived().await, [0_i64; 0]);
}

#[laravel::test(app = with_shared_database)]
async fn the_archive_runs_every_day(_app: Application) {
    let cli = Cli::new().await;
    let output = cli.run(&["schedule:list", "--json"]);
    assert!(output.status.success(), "schedule:list failed: {}", text(&output));
    let tasks: Value = serde_json::from_slice(&output.stdout).expect("schedule:list prints JSON");
    assert!(contains_str(&tasks, "30 2 * * *"), "no task runs every day at 02:30 in {tasks}");
}
