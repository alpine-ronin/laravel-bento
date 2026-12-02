
#[laravel::test]
async fn the_status_route_reports_ok(app: Application) {
    app.get("/api/status").await.assert_ok().assert_exact_json(json!({ "status": "ok" }));
}

#[laravel::test]
async fn a_valid_contact_is_created(app: Application) {
    let response = app
        .post("/api/contact")
        .json(json!({ "name": "Ada", "email": "ada@example.com", "message": "Hello there, Ada here." }))
        .await;
    response.assert_created();
    let json = response.json();
    for value in ["Ada", "ada@example.com", "Hello there, Ada here."] {
        assert!(contains_str(&json, value), "`{value}` missing from {json}");
    }
}

#[laravel::test]
async fn every_contact_field_is_required(app: Application) {
    app.post("/api/contact")
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "email", "message"]);
}

#[laravel::test]
async fn the_contact_email_must_be_valid(app: Application) {
    app.post("/api/contact")
        .json(json!({ "name": "Ada", "email": "not-an-email", "message": "Hello there, Ada here." }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);
}

#[laravel::test]
async fn the_contact_message_needs_ten_characters(app: Application) {
    app.post("/api/contact")
        .json(json!({ "name": "Ada", "email": "ada@example.com", "message": "Too short" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["message"]);
    app.post("/api/contact")
        .json(json!({ "name": "Ada", "email": "ada@example.com", "message": "Ten chars!" }))
        .await
        .assert_created();
}
