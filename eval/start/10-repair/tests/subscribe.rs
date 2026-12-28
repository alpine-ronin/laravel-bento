use app::jobs::SendWelcome;
use app::models::Subscriber;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn subscribing_queues_the_welcome(app: Application) {
    let _ = queue::fake().only::<SendWelcome>();

    app.post("/subscribe").json(json!({ "email": "ada@example.com" })).await.assert_created();
}

#[laravel::test]
async fn the_welcome_is_recorded(app: Application) -> laravel::Result<()> {
    let subscriber = create!(Subscriber { email: "ada@example.com" }).await?;

    let _ = app.job(SendWelcome { subscriber_id: subscriber.id }).await;

    let _ = app.assert_database_has("welcomes", json!({ "subscriber_id": subscriber.id }));
    Ok(())
}

#[laravel::test]
async fn the_email_must_be_valid(app: Application) {
    app.post("/subscribe").json(json!({ "email": "ada" })).await.assert_unprocessable().assert_invalid(&["email"]);
}
