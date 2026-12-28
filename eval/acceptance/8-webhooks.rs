
use app::models::User;
use laravel::http::Method;

/// A call from another company's server. The test client's default `sec-fetch-site: same-origin` is what a page of
/// the app itself sends, and lets any request through the CSRF protection.
async fn call(app: &Application, method: Method, path: &str, body: &str) -> u16 {
    let mut request = app.request(method, path).header("sec-fetch-site", "cross-site");
    if !body.is_empty() {
        request = request.header("content-type", "application/json").body(body.to_string());
    }
    request.await.status().as_u16()
}

/// (method, path, body) of every recorded call, oldest first.
async fn recorded() -> Vec<(String, String, String)> {
    let rows = db::query!("SELECT method, path, CAST(body AS TEXT) AS body FROM hook_calls ORDER BY id").select().await;
    let rows = rows.expect("read the calls");
    rows.iter()
        .map(|row| {
            let body = row.try_get::<Option<String>>("body").unwrap().unwrap_or_default();
            (row.try_get("method").unwrap(), row.try_get("path").unwrap(), body)
        })
        .collect()
}

async fn seed(tag: &str) -> i64 {
    let given = [("method", json!("POST")), ("path", json!(tag)), ("body", json!(format!("body-{tag}")))];
    insert_row("hook_calls", tag, &given).await
}

async fn records(app: &Application, method: Method) {
    let status = call(app, method.clone(), "/hooks/github", r#"{"a":1}"#).await;
    assert_eq!(status, 202, "{method} got {status}");
    let expected = (method.to_string(), "github".to_string(), r#"{"a":1}"#.to_string());
    assert_eq!(recorded().await, [expected]);
}

#[laravel::test]
async fn a_post_is_recorded(app: Application) {
    records(&app, Method::POST).await;
}

#[laravel::test]
async fn a_put_is_recorded(app: Application) {
    records(&app, Method::PUT).await;
}

#[laravel::test]
async fn a_patch_is_recorded(app: Application) {
    records(&app, Method::PATCH).await;
}

#[laravel::test]
async fn a_delete_is_recorded(app: Application) {
    records(&app, Method::DELETE).await;
}

#[laravel::test]
async fn a_get_without_a_body_is_recorded(app: Application) {
    assert_eq!(call(&app, Method::GET, "/hooks/ping", "").await, 202);
    assert_eq!(recorded().await, [("GET".to_string(), "ping".to_string(), String::new())]);
}

#[laravel::test]
async fn a_path_has_any_number_of_segments(app: Application) {
    assert_eq!(call(&app, Method::POST, "/hooks/billing/eu/invoices", "{}").await, 202);
    assert_eq!(recorded().await[0].1, "billing/eu/invoices");
}

#[laravel::test]
async fn the_body_is_kept_as_received(app: Application) {
    let body = "{ \"note\": \"  padded  \",\n  \"empty\": \"\", \"b\": 1, \"a\": 2 }\n";
    assert_eq!(call(&app, Method::POST, "/hooks/github", body).await, 202);
    assert_eq!(recorded().await[0].2, body);
}

#[laravel::test]
async fn users_list_the_calls_latest_first(app: Application) {
    let (first, second) = (seed("first").await, seed("second").await);
    let ada = User::factory().create().await.expect("create the user");
    let response = app.get("/admin/hooks").acting_as(&ada).await;
    response.assert_ok();
    let json = response.json();
    for (id, tag) in [(first, "first"), (second, "second")] {
        let item = find(&json, "id", &json!(id)).unwrap_or_else(|| panic!("call {id} missing from {json}"));
        assert_eq!(item["method"], "POST");
        assert_eq!(item["path"], tag);
        assert_eq!(item["body"], format!("body-{tag}"));
    }
    let text = json.to_string();
    assert!(text.find("body-second") < text.find("body-first"), "not latest first: {json}");
}

#[laravel::test]
async fn users_delete_a_call(app: Application) {
    let id = seed("first").await;
    let ada = User::factory().create().await.expect("create the user");
    let status = app.delete(format!("/admin/hooks/{id}")).acting_as(&ada).await.status().as_u16();
    assert!(status < 400, "delete got {status}");
    assert!(recorded().await.is_empty(), "the call is still there");
}

#[laravel::test]
async fn guests_cannot_reach_the_admin(app: Application) {
    let id = seed("first").await;
    let list = app.get("/admin/hooks").await;
    let status = list.status().as_u16();
    assert!(status == 401 || status == 403 || (300..400).contains(&status), "guest list got {status}");
    assert!(!list.text().contains("body-first"), "a guest reads the calls");
    let status = app.delete(format!("/admin/hooks/{id}")).await.status().as_u16();
    assert!(status == 401 || status == 403 || (300..400).contains(&status), "guest delete got {status}");
    assert_eq!(recorded().await.len(), 1, "a guest deleted a call");
}
