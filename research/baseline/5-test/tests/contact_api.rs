use laravel::testing::TestClient;
use serde_json::{Value, json};

async fn client() -> TestClient {
    TestClient::new(app::configure()).await
}

#[tokio::test]
async fn status_returns_ok() {
    let res = client().await.get("/api/status").send().await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.json::<Value>().await, json!({"status": "ok"}));
}

#[tokio::test]
async fn contact_success_returns_201_with_data() {
    let body = json!({"name": "Ada", "email": "ada@example.com", "message": "Hello there, friend"});
    let res = client().await.post("/api/contact").json(&body).send().await;
    assert_eq!(res.status(), 201);
    assert_eq!(res.json::<Value>().await, body);
}

#[tokio::test]
async fn contact_missing_fields_return_422_with_each_error() {
    let res = client().await.post("/api/contact").json(&json!({})).send().await;
    assert_eq!(res.status(), 422);
    let v = res.json::<Value>().await;
    for f in ["name", "email", "message"] {
        assert!(v["errors"][f][0].is_string(), "missing error for {f}");
    }
}

#[tokio::test]
async fn contact_invalid_email_returns_422() {
    let body = json!({"name": "Ada", "email": "nope", "message": "Hello there, friend"});
    let res = client().await.post("/api/contact").json(&body).send().await;
    assert_eq!(res.status(), 422);
    let v = res.json::<Value>().await;
    assert!(v["errors"]["email"][0].is_string());
    assert!(v["errors"]["name"].is_null());
}

#[tokio::test]
async fn contact_short_message_returns_422() {
    let body = json!({"name": "Ada", "email": "ada@example.com", "message": "short"});
    let res = client().await.post("/api/contact").json(&body).send().await;
    assert_eq!(res.status(), 422);
    let v = res.json::<Value>().await;
    assert!(v["errors"]["message"][0].is_string());
}
