use app::jobs::SendWelcome;
use app::models::Subscriber;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn subscribing_queues_the_welcome(app: Application) {
    let queue = queue::fake().only::<SendWelcome>();

    app.post("/subscribe").json(json!({ "email": "ada@example.com" })).await.assert_created();

    queue.assert_pushed::<SendWelcome>();
}

#[laravel::test]
async fn the_welcome_is_recorded(app: Application) -> laravel::Result<()> {
    let subscriber = create!(Subscriber { email: "ada@example.com" }).await?;

    app.job(SendWelcome { subscriber_id: subscriber.id }).await.assert_succeeded();

    app.assert_database_has("welcomes", json!({ "subscriber_id": subscriber.id })).await;
    Ok(())
}

#[laravel::test]
async fn the_email_must_be_valid(app: Application) {
    app.post("/subscribe").json(json!({ "email": "ada" })).await.assert_unprocessable().assert_invalid(&["email"]);
}
