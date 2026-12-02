
async fn seed_user() {
    let password = laravel::hash::make("secret-password").await.expect("hash the password");
    insert_row(
        "users",
        "ada",
        &[
            ("name", json!("Ada Lovelace")),
            ("email", json!("ada@example.com")),
            ("password", json!(password.into_string())),
        ],
    )
    .await;
}

fn login_ok(status: u16) -> bool {
    status < 400
}

#[laravel::test]
async fn a_user_logs_in_and_sees_their_dashboard(app: Application) {
    seed_user().await;

    let login = app
        .post("/login")
        .json(json!({ "email": "ada@example.com", "password": "secret-password" }))
        .await;
    assert!(login_ok(login.status().as_u16()), "login failed: {}", login.status());

    let dashboard = app.get("/dashboard").with_cookies_from(&login).await;
    dashboard.assert_ok();
    let json = dashboard.json();
    assert!(contains_str(&json, "Ada Lovelace"), "no name in {json}");
    assert!(contains_str(&json, "ada@example.com"), "no email in {json}");
}

#[laravel::test]
async fn guests_cannot_reach_the_dashboard(app: Application) {
    let response = app.get("/dashboard").await;
    let status = response.status().as_u16();
    assert!(status == 401 || status == 403 || (300..400).contains(&status), "guest got {status}");
}

#[laravel::test]
async fn a_wrong_password_does_not_log_in(app: Application) {
    seed_user().await;

    let login = app
        .post("/login")
        .json(json!({ "email": "ada@example.com", "password": "wrong-password" }))
        .await;
    let status = login.status().as_u16();
    assert!((400..500).contains(&status) && status != 404 && status != 405, "wrong password got {status}");
    let status = app.get("/dashboard").with_cookies_from(&login).await.status();
    assert_ne!(status, 200, "a wrong password reached the dashboard");
}

#[laravel::test]
async fn login_input_is_validated(app: Application) {
    app.post("/login").json(json!({})).await.assert_unprocessable();
    app.post("/login")
        .json(json!({ "email": "not-an-email", "password": "secret-password" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn logout_ends_the_session(app: Application) {
    seed_user().await;

    let login = app
        .post("/login")
        .json(json!({ "email": "ada@example.com", "password": "secret-password" }))
        .await;
    assert!(login_ok(login.status().as_u16()), "login failed: {}", login.status());

    let logout = app.post("/logout").with_cookies_from(&login).await;
    assert!(logout.status().as_u16() < 400, "logout failed: {}", logout.status());

    let status = app.get("/dashboard").with_cookies_from(&login).await.status();
    assert_ne!(status, 200, "the old session still reaches the dashboard after logout");
    let status = app.get("/dashboard").with_cookies_from(&logout).await.status();
    assert_ne!(status, 200, "the session after logout still reaches the dashboard");
}
