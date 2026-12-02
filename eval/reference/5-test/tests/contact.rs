use laravel::testing::prelude::*;

#[laravel::test]
async fn the_status_is_ok(app: Application) {
    app.get("/api/status").await.assert_ok().assert_exact_json(json!({ "status": "ok" }));
}

#[laravel::test]
async fn a_contact_message_is_accepted(app: Application) {
    let message = json!({ "name": "Ada", "email": "ada@example.com", "message": "Hello there, Ada here." });
    app.post("/api/contact").json(message.clone()).await.assert_created().assert_json(message);
}

#[laravel::test]
async fn every_field_is_required(app: Application) {
    app.post("/api/contact")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "email", "message"]);
}

#[laravel::test]
async fn the_email_must_be_valid_and_the_message_long_enough(app: Application) {
    app.post("/api/contact")
        .json(json!({ "name": "Ada", "email": "nope", "message": "Too short" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email", "message"])
        .assert_valid(&["name"]);
}
