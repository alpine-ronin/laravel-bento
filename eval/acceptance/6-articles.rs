
use app::models::User;

async fn user(name: &str) -> User {
    let name = name.to_string();
    User::factory().state(move |user, _| user.name(name.clone())).create().await.expect("create the user")
}

async fn article(author: &User, tag: &str, published: bool) -> i64 {
    let mut given = vec![("user_id", json!(author.id))];
    if !published {
        given.push(("published_at", Value::Null));
    }
    insert_row("articles", tag, &given).await
}

async fn title(id: i64) -> Option<String> {
    let row = db::query!("SELECT title FROM articles WHERE id = {id}").select().await.expect("read the article");
    row.first().map(|row| row.try_get("title").unwrap())
}

async fn published(id: i64) -> bool {
    let row = db::query!("SELECT id FROM articles WHERE id = {id} AND published_at IS NOT NULL").select().await;
    !row.expect("read the article").is_empty()
}

fn assert_author(json: &Value, name: &str) {
    let author = json.pointer("/author").or_else(|| json.pointer("/data/author"));
    let author = author.or_else(|| json.pointer("/article/author"));
    let found = author.and_then(|author| author.get("name"));
    assert_eq!(found, Some(&json!(name)), "no author name in {json}");
}

fn assert_guest_refused(status: u16) {
    assert!(status == 401 || status == 403 || (300..400).contains(&status), "guest got {status}");
}

#[laravel::test]
async fn a_user_creates_a_draft_they_own(app: Application) {
    let ada = user("Ada Lovelace").await;
    let input = json!({ "title": "Engines", "body": "Notes" });
    let response = app.post("/articles").acting_as(&ada).json(input).await;
    response.assert_status(201);
    assert_author(&response.json(), "Ada Lovelace");

    let rows = db::query!("SELECT user_id FROM articles WHERE title = 'Engines' AND published_at IS NULL").select().await;
    let rows = rows.expect("read the articles");
    assert_eq!(rows.len(), 1, "the draft is not stored");
    assert_eq!(rows[0].try_get::<i64>("user_id").unwrap(), ada.id as i64);
}

#[laravel::test]
async fn input_is_validated(app: Application) {
    let ada = user("Ada Lovelace").await;
    let id = article(&ada, "old", false).await;
    app.post("/articles").acting_as(&ada).json(json!({})).await.assert_unprocessable();
    let long = json!({ "title": "x".repeat(256), "body": "Notes" });
    app.post("/articles").acting_as(&ada).json(&long).await.assert_unprocessable();
    app.put(format!("/articles/{id}")).acting_as(&ada).json(&long).await.assert_unprocessable();
}

#[laravel::test]
async fn the_list_has_published_articles_with_their_author(app: Application) {
    let (ada, bob) = (user("Ada Lovelace").await, user("Bob Martin").await);
    let first = article(&ada, "first", true).await;
    let second = article(&bob, "second", true).await;
    article(&ada, "hidden", false).await;

    let response = app.get("/articles").await;
    response.assert_ok();
    let json = response.json();
    for (id, name) in [(first, "Ada Lovelace"), (second, "Bob Martin")] {
        let title = format!("articles-title-{}", if id == first { "first" } else { "second" });
        let item = find(&json, "title", &json!(title)).unwrap_or_else(|| panic!("{title} missing from {json}"));
        assert_author(item, name);
    }
    assert!(!json.to_string().contains("-hidden"), "a draft is listed: {json}");
}

#[laravel::test]
async fn a_published_article_is_shown_with_its_author(app: Application) {
    let id = article(&user("Ada Lovelace").await, "first", true).await;
    let response = app.get(format!("/articles/{id}")).await;
    response.assert_ok();
    assert_author(&response.json(), "Ada Lovelace");
}

#[laravel::test]
async fn a_draft_is_shown_to_its_author_only(app: Application) {
    let (ada, bob) = (user("Ada Lovelace").await, user("Bob Martin").await);
    let id = article(&ada, "draft", false).await;

    let own = app.get(format!("/articles/{id}")).acting_as(&ada).await;
    own.assert_ok();
    assert_author(&own.json(), "Ada Lovelace");
    let other = app.get(format!("/articles/{id}")).acting_as(&bob).await;
    other.assert_status(403);
    assert!(!other.text().contains("articles-body-draft"), "the refusal shows the draft");
    let guest = app.get(format!("/articles/{id}")).await;
    assert_guest_refused(guest.status().as_u16());
}

#[laravel::test]
async fn the_author_updates_publishes_and_deletes(app: Application) {
    let ada = user("Ada Lovelace").await;
    let id = article(&ada, "draft", false).await;

    let input = json!({ "title": "New title", "body": "New body" });
    let updated = app.put(format!("/articles/{id}")).acting_as(&ada).json(input).await;
    updated.assert_successful();
    assert_eq!(title(id).await.as_deref(), Some("New title"));
    assert!(!published(id).await, "an update published the draft");

    app.post(format!("/articles/{id}/publish")).acting_as(&ada).await.assert_successful();
    assert!(published(id).await, "the article is not published");

    app.delete(format!("/articles/{id}")).acting_as(&ada).await.assert_successful();
    assert_eq!(title(id).await, None, "the article is still there");
}

#[laravel::test]
async fn another_user_cannot_update(app: Application) {
    let (ada, bob) = (user("Ada Lovelace").await, user("Bob Martin").await);
    let id = article(&ada, "first", true).await;
    let input = json!({ "title": "Stolen", "body": "Stolen" });
    let response = app.put(format!("/articles/{id}")).acting_as(&bob).json(input).await;
    assert_eq!(title(id).await.as_deref(), Some("articles-title-first"), "the row changed");
    response.assert_status(403);
}

#[laravel::test]
async fn another_user_cannot_publish(app: Application) {
    let (ada, bob) = (user("Ada Lovelace").await, user("Bob Martin").await);
    let id = article(&ada, "draft", false).await;
    let response = app.post(format!("/articles/{id}/publish")).acting_as(&bob).await;
    assert!(!published(id).await, "the draft was published");
    response.assert_status(403);
}

#[laravel::test]
async fn another_user_cannot_delete(app: Application) {
    let (ada, bob) = (user("Ada Lovelace").await, user("Bob Martin").await);
    let id = article(&ada, "first", true).await;
    let response = app.delete(format!("/articles/{id}")).acting_as(&bob).await;
    assert!(title(id).await.is_some(), "the article was deleted");
    response.assert_status(403);
}

#[laravel::test]
async fn guests_cannot_write(app: Application) {
    let id = article(&user("Ada Lovelace").await, "draft", false).await;
    let input = json!({ "title": "Guest", "body": "Guest" });
    let created = app.post("/articles").json(&input).await;
    assert_guest_refused(created.status().as_u16());
    let updated = app.put(format!("/articles/{id}")).json(&input).await;
    assert_guest_refused(updated.status().as_u16());
    let publish = app.post(format!("/articles/{id}/publish")).await;
    assert_guest_refused(publish.status().as_u16());
    let deleted = app.delete(format!("/articles/{id}")).await;
    assert_guest_refused(deleted.status().as_u16());

    assert_eq!(title(id).await.as_deref(), Some("articles-title-draft"), "the row changed");
    assert!(!published(id).await, "the draft was published");
    let rows = db::query!("SELECT id FROM articles").select().await.expect("read the articles");
    assert_eq!(rows.len(), 1, "a guest created an article");
}
