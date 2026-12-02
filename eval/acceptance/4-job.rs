
#[laravel::test]
async fn a_visitor_subscribes(app: Application) {
    // TASK.md does not fix the response: JSON or a redirect back to a form are both valid.
    let status = app
        .post("/newsletter/subscribe")
        .json(json!({ "email": "ada@example.com" }))
        .await
        .status();
    assert!(status.as_u16() < 400, "subscribe failed: {status}");
}

#[laravel::test]
async fn the_email_is_validated(app: Application) {
    app.post("/newsletter/subscribe").json(json!({})).await.assert_unprocessable();
    app.post("/newsletter/subscribe")
        .json(json!({ "email": "not-an-email" }))
        .await
        .assert_unprocessable();
}
