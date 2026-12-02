
#[laravel::test]
async fn a_visitor_subscribes(app: Application) {
    app.post("/newsletter/subscribe")
        .json(json!({ "email": "ada@example.com" }))
        .await
        .assert_successful();
}

#[laravel::test]
async fn the_email_is_validated(app: Application) {
    app.post("/newsletter/subscribe").json(json!({})).await.assert_unprocessable();
    app.post("/newsletter/subscribe")
        .json(json!({ "email": "not-an-email" }))
        .await
        .assert_unprocessable();
}
