
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{LazyLock, Mutex};

use laravel::time::ToSpan;

/// A real server in the provider's place, so that any HTTP client works. The currency decides the answer; each test
/// has currencies of its own, since the count of requests is shared.
struct Provider {
    url: String,
    requests: Mutex<HashMap<String, usize>>,
}

static PROVIDER: LazyLock<Provider> = LazyLock::new(|| {
    let listener = TcpListener::bind("127.0.0.1:0").expect("start the provider");
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            let _ = reader.read_line(&mut request);
            let mut header = String::new();
            while reader.read_line(&mut header).is_ok_and(|read| read > 2) {
                header.clear();
            }
            let path = request.split_whitespace().nth(1).unwrap_or_default();
            let currency = path.trim_start_matches('/').to_uppercase();
            let count = {
                let mut requests = PROVIDER.requests.lock().unwrap();
                let count = requests.entry(currency.clone()).or_default();
                *count += 1;
                *count
            };
            let (status, body) = match currency.as_str() {
                "XXX" => ("404 Not Found", "{}"),
                "JPY" => ("503 Service Unavailable", "{}"),
                "GBP" if count < 3 => ("503 Service Unavailable", "{}"),
                "CHF" if count <= 3 => ("500 Internal Server Error", "{}"),
                _ => ("200 OK", r#"{"rate": 1.08}"#),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    Provider { url, requests: Mutex::default() }
});

fn requests(currency: &str) -> usize {
    PROVIDER.requests.lock().unwrap().get(currency).copied().unwrap_or_default()
}

fn with_provider() -> Application {
    app::testing::configure()
        .with_env("RATES_URL", &PROVIDER.url)
        .with_env("APP_KEY", "base64:MDEyMzQ1Njc4OTAxMjM0NTY3ODkwMTIzNDU2Nzg5MDE=")
        .create()
}

/// Ask for a link to share the currency's rate; returns its path and query.
async fn link(app: &Application, currency: &str) -> String {
    let response = app.post(&format!("/api/rates/{currency}/links")).await;
    response.assert_created();
    let json = response.json();
    let url = json["url"].as_str().unwrap_or_else(|| panic!("no url in {json}")).to_string();
    let start = url.find("/shared/rates/").unwrap_or_else(|| panic!("{url} is not a link to /shared/rates"));
    url[start..].to_string()
}

#[laravel::test(app = with_provider)]
async fn a_rate_is_returned(app: Application) {
    app.get("/api/rates/EUR").await.assert_ok().assert_json(json!({ "currency": "EUR", "rate": 1.08 }));
}

#[laravel::test(app = with_provider)]
async fn an_unknown_currency_is_not_found(app: Application) {
    app.get("/api/rates/XXX").await.assert_not_found();
    // The route itself exists.
    app.get("/api/rates/HUF").await.assert_ok();
}

#[laravel::test(app = with_provider)]
async fn a_failing_provider_is_asked_again(app: Application) {
    app.get("/api/rates/GBP").await.assert_ok().assert_json(json!({ "currency": "GBP", "rate": 1.08 }));
    assert_eq!(requests("GBP"), 3);
}

#[laravel::test(app = with_provider)]
async fn it_gives_up_after_three_requests(app: Application) {
    let status = app.get("/api/rates/JPY").await.status().as_u16();
    assert_eq!((status, requests("JPY")), (503, 3), "(status, requests to the provider)");
}

#[laravel::test(app = with_provider)]
async fn a_rate_is_kept_for_ten_minutes(app: Application) {
    app.get("/api/rates/SEK").await.assert_ok();
    app.travel(9.minutes());
    app.get("/api/rates/SEK").await.assert_ok().assert_json(json!({ "currency": "SEK", "rate": 1.08 }));
    assert_eq!(requests("SEK"), 1, "the provider was asked again within 10 minutes");
    app.travel(2.minutes());
    app.get("/api/rates/SEK").await.assert_ok();
    assert_eq!(requests("SEK"), 2, "the provider was not asked again after 10 minutes");
}

#[laravel::test(app = with_provider)]
async fn a_failure_is_not_kept(app: Application) {
    let status = app.get("/api/rates/CHF").await.status().as_u16();
    assert_eq!(status, 503);
    app.get("/api/rates/CHF").await.assert_ok().assert_json(json!({ "currency": "CHF", "rate": 1.08 }));
}

#[laravel::test(app = with_provider)]
async fn a_link_shows_the_rate_to_anyone(app: Application) {
    let link = link(&app, "NOK").await;
    app.get(&link).await.assert_ok().assert_json(json!({ "currency": "NOK", "rate": 1.08 }));
    app.travel(29.minutes());
    app.get(&link).await.assert_ok();
}

#[laravel::test(app = with_provider)]
async fn a_link_stops_after_thirty_minutes(app: Application) {
    let link = link(&app, "DKK").await;
    app.travel(31.minutes());
    app.get(&link).await.assert_forbidden();
}

#[laravel::test(app = with_provider)]
async fn a_changed_or_missing_link_is_refused(app: Application) {
    let link = link(&app, "PLN").await;
    app.get("/shared/rates/PLN").await.assert_forbidden();
    app.get(&link.replace("PLN", "CZK")).await.assert_forbidden();
}
