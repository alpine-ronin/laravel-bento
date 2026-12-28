
/// The app as in production for the queue: jobs are stored, not run at once.
fn with_database_queue() -> Application {
    app::testing::configure().with_env("QUEUE_CONNECTION", "database").create()
}

async fn count(table: &str) -> usize {
    db::table(table).count().await.expect("count the rows") as usize
}

#[laravel::test(app = with_database_queue)]
async fn subscribing_queues_one_welcome(app: Application) {
    app.post("/subscribe").json(json!({ "email": "ada@example.com" })).await.assert_created();
    assert_eq!(count("subscribers").await, 1, "the subscriber is not stored");
    assert_eq!(count("jobs").await, 1, "one welcome is queued");
}

#[laravel::test(app = with_database_queue)]
async fn the_worker_welcomes_the_subscriber(app: Application) {
    // The table first: without it the count below would panic for another reason than the one tested.
    let table = db::query!("SELECT name FROM sqlite_master WHERE name = 'welcomes'").select().await;
    assert_eq!(table.expect("read the schema").len(), 1, "the `welcomes` table does not exist");
    let id = insert_row("subscribers", "ada", &[("email", json!("ada@example.com"))]).await;
    app::jobs::SendWelcome { subscriber_id: id }.dispatch().await.expect("queue the welcome");
    let queue = db::query!("SELECT queue FROM jobs").select().await.expect("read the jobs");
    let queue: String = queue.first().expect("no job is queued").try_get("queue").unwrap();
    app.command(&format!("queue:work --stop-when-empty --queue={queue}")).await.assert_successful();
    let welcomes = db::query!("SELECT subscriber_id FROM welcomes WHERE sent_at IS NOT NULL").select().await;
    let welcomes = welcomes.expect("read the welcomes");
    assert_eq!(welcomes.len(), 1, "the subscriber is not welcomed");
    assert_eq!(welcomes[0].try_get::<i64>("subscriber_id").unwrap(), id);
}

#[laravel::test]
async fn the_email_is_still_validated(app: Application) {
    app.post("/subscribe").json(json!({ "email": "ada" })).await.assert_unprocessable().assert_invalid(&["email"]);
    let taken = json!({ "email": "ada@example.com" });
    app.post("/subscribe").json(taken.clone()).await.assert_created();
    app.post("/subscribe").json(taken).await.assert_unprocessable().assert_invalid(&["email"]);
}
