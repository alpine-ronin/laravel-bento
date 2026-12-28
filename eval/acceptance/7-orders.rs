
use app::models::User;

/// The app as in production for the queue: jobs are stored, not run at once.
fn with_database_queue() -> Application {
    app::testing::configure().with_env("QUEUE_CONNECTION", "database").create()
}

async fn user() -> User {
    User::factory().create().await.expect("create the user")
}

async fn product(stock: i64) -> i64 {
    insert_row("products", "lamp", &[("stock", json!(stock)), ("price", json!(1500))]).await
}

async fn stock(id: i64) -> i64 {
    let rows = db::query!("SELECT stock FROM products WHERE id = {id}").select().await.expect("read the stock");
    rows[0].try_get("stock").unwrap()
}

async fn orders() -> usize {
    db::query!("SELECT id FROM orders").select().await.expect("read the orders").len()
}

async fn jobs() -> usize {
    db::query!("SELECT id FROM jobs").select().await.expect("read the jobs").len()
}

#[laravel::test(app = with_database_queue)]
async fn an_order_takes_stock_and_queues_one_confirmation(app: Application) {
    let (ada, lamp) = (user().await, product(5).await);
    let input = json!({ "product_id": lamp, "quantity": 5 });
    let response = app.post("/orders").acting_as(&ada).json(input).await;
    assert!(response.status().as_u16() < 400, "order failed: {}", response.status());

    let rows = db::query!("SELECT user_id, product_id, quantity FROM orders").select().await.expect("read the orders");
    assert_eq!(rows.len(), 1, "the order is not stored");
    assert_eq!(rows[0].try_get::<i64>("user_id").unwrap(), ada.id as i64);
    assert_eq!(rows[0].try_get::<i64>("product_id").unwrap(), lamp);
    assert_eq!(rows[0].try_get::<i64>("quantity").unwrap(), 5);
    assert_eq!(stock(lamp).await, 0);
    assert_eq!(jobs().await, 1, "one confirmation is queued");
}

#[laravel::test(app = with_database_queue)]
async fn the_worker_confirms_the_order(app: Application) {
    let (ada, lamp) = (user().await, product(5).await);
    let input = json!({ "product_id": lamp, "quantity": 2 });
    let response = app.post("/orders").acting_as(&ada).json(input).await;
    assert!(response.status().as_u16() < 400, "order failed: {}", response.status());
    let queue = db::query!("SELECT queue FROM jobs").select().await.expect("read the jobs");
    let queue: String = queue.first().expect("no job is queued").try_get("queue").unwrap();
    app.command(&format!("queue:work --stop-when-empty --queue={queue}")).await.assert_successful();
    let confirmed = db::query!("SELECT id FROM orders WHERE confirmed_at IS NOT NULL").select().await;
    assert_eq!(confirmed.expect("read the orders").len(), 1, "the order is not confirmed");
}

#[laravel::test(app = with_database_queue)]
async fn a_short_stock_refuses_the_order(app: Application) {
    let (ada, lamp) = (user().await, product(3).await);
    let input = json!({ "product_id": lamp, "quantity": 4 });
    let response = app.post("/orders").acting_as(&ada).json(input).await;
    response.assert_unprocessable();
    let json = response.json();
    assert!(json.pointer("/errors/quantity").is_some(), "no error on quantity in {json}");
    assert_eq!(stock(lamp).await, 3, "the stock changed");
    assert_eq!(orders().await, 0, "an order was stored");
    assert_eq!(jobs().await, 0, "a confirmation was queued");
}

#[laravel::test]
async fn a_short_stock_sends_the_form_back_with_the_error(app: Application) {
    let (ada, lamp) = (user().await, product(3).await);
    let page = format!("/products/{lamp}");
    let invalid = json!({ "product_id": lamp, "quantity": 0 });
    app.post("/orders").acting_as(&ada).from(&page).form(invalid).await.assert_redirect_back_with_errors(&["quantity"]);
    let short = json!({ "product_id": lamp, "quantity": 4 });
    app.post("/orders").acting_as(&ada).from(&page).form(short).await.assert_redirect_back_with_errors(&["quantity"]);
    assert_eq!(stock(lamp).await, 3, "the stock changed");
}

#[laravel::test]
async fn order_input_is_validated(app: Application) {
    let (ada, lamp) = (user().await, product(3).await);
    for input in [
        json!({}),
        json!({ "product_id": 999_999, "quantity": 1 }),
        json!({ "product_id": lamp, "quantity": 0 }),
        json!({ "product_id": lamp, "quantity": -2 }),
    ] {
        app.post("/orders").acting_as(&ada).json(input).await.assert_unprocessable();
    }
    assert_eq!(stock(lamp).await, 3, "the stock changed");
}

#[laravel::test]
async fn guests_cannot_order(app: Application) {
    let lamp = product(3).await;
    let status = app.post("/orders").json(json!({ "product_id": lamp, "quantity": 1 })).await.status().as_u16();
    assert!(status == 401 || status == 403 || (300..400).contains(&status), "guest got {status}");
    assert_eq!(stock(lamp).await, 3, "the stock changed");
}

#[laravel::test]
async fn a_new_user_orders_straight_away(app: Application) {
    let lamp = product(3).await;
    let input = json!({ "name": "Ada", "email": "ada@example.com", "password": "secret-password" });
    let registered = app.post("/register").json(input).await;
    assert!(registered.status().as_u16() < 400, "register failed: {}", registered.status());

    let input = json!({ "product_id": lamp, "quantity": 1 });
    let status = app.post("/orders").with_cookies_from(&registered).json(input).await.status().as_u16();
    assert!(status < 400, "the new user's order got {status}");
    assert_eq!(orders().await, 1, "the order is not stored");
}

#[laravel::test]
async fn registration_is_validated(app: Application) {
    app.post("/register").json(json!({})).await.assert_unprocessable();
    let short = json!({ "name": "Ada", "email": "ada@example.com", "password": "short" });
    app.post("/register").json(short).await.assert_unprocessable();
    let email = json!({ "name": "Ada", "email": "not-an-email", "password": "secret-password" });
    app.post("/register").json(email).await.assert_unprocessable();
}
