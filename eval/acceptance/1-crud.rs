
async fn create_post(app: &Application, title: &str) -> i64 {
    let response = app
        .post("/posts")
        .json(json!({ "title": title, "body": "Some body" }))
        .await;
    response.assert_successful();
    let json = response.json();
    let post = find(&json, "title", &json!(title)).expect("the created post is in the response");
    post["id"].as_i64().expect("the created post has an integer id")
}

#[laravel::test]
async fn posts_can_be_created_listed_and_shown(app: Application) {
    let id = create_post(&app, "First post").await;
    create_post(&app, "Second post").await;

    let list = app.get("/posts").await;
    list.assert_ok();
    let json = list.json();
    assert!(find(&json, "title", &json!("First post")).is_some(), "list misses a post: {json}");
    assert!(find(&json, "title", &json!("Second post")).is_some(), "list misses a post: {json}");

    let show = app.get(&format!("/posts/{id}")).await;
    show.assert_ok();
    let json = show.json();
    let post = find(&json, "id", &json!(id)).expect("show returns the post");
    assert_eq!(post["title"], json!("First post"));
    assert_eq!(post["body"], json!("Some body"));
}

#[laravel::test]
async fn a_post_can_be_updated(app: Application) {
    let id = create_post(&app, "Before").await;
    let payload = json!({ "title": "After", "body": "New body" });

    let mut response = app.put(&format!("/posts/{id}")).json(payload.clone()).await;
    if response.status() == 405 || response.status() == 404 {
        response = app.patch(&format!("/posts/{id}")).json(payload).await;
    }
    response.assert_successful();

    let json = app.get(&format!("/posts/{id}")).await.json();
    let post = find(&json, "id", &json!(id)).expect("show returns the post");
    assert_eq!(post["title"], json!("After"));
    assert_eq!(post["body"], json!("New body"));
}

#[laravel::test]
async fn a_post_can_be_deleted(app: Application) {
    let id = create_post(&app, "Doomed").await;

    app.delete(&format!("/posts/{id}")).await.assert_successful();
    app.get(&format!("/posts/{id}")).await.assert_not_found();
}

#[laravel::test]
async fn create_rejects_invalid_input(app: Application) {
    app.post("/posts").json(json!({})).await.assert_unprocessable();
    app.post("/posts")
        .json(json!({ "title": "x".repeat(256), "body": "Some body" }))
        .await
        .assert_unprocessable();
    app.post("/posts").json(json!({ "title": "Title" })).await.assert_unprocessable();
}

#[laravel::test]
async fn update_rejects_invalid_input(app: Application) {
    let id = create_post(&app, "Valid").await;
    let payload = json!({ "title": "", "body": "" });

    let mut response = app.put(&format!("/posts/{id}")).json(payload.clone()).await;
    if response.status() == 405 || response.status() == 404 {
        response = app.patch(&format!("/posts/{id}")).json(payload).await;
    }
    response.assert_unprocessable();
}
