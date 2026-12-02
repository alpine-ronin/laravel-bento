
/// Two authors, the first with two books, the second with one. Returns (author, other author, book ids).
async fn seed() -> (i64, i64, Vec<i64>) {
    let ada = insert_row("authors", "ada", &[]).await;
    let other = insert_row("authors", "other", &[]).await;
    let books = vec![
        insert_row("books", "ada-1", &[("author_id", json!(ada))]).await,
        insert_row("books", "ada-2", &[("author_id", json!(ada))]).await,
    ];
    insert_row("books", "other-1", &[("author_id", json!(other))]).await;
    (ada, other, books)
}

#[laravel::test]
async fn an_authors_books_are_listed(app: Application) {
    let (ada, _, books) = seed().await;

    let response = app.get(&format!("/authors/{ada}/books")).await;
    response.assert_ok();
    let json = response.json();
    for id in books {
        assert!(find(&json, "id", &json!(id)).is_some(), "book {id} missing from {json}");
    }
    assert!(!json.to_string().contains("-other-1"), "another author's book is listed: {json}");
}

#[laravel::test]
async fn an_unknown_author_is_a_404(app: Application) {
    seed().await;
    app.get("/authors/999999/books").await.assert_not_found();
}

#[laravel::test]
async fn a_book_is_shown_with_its_author(app: Application) {
    let (_, _, books) = seed().await;

    let response = app.get(&format!("/books/{}", books[1])).await;
    response.assert_ok();
    let json = response.json();
    assert!(find(&json, "id", &json!(books[1])).is_some(), "the book is missing from {json}");
    assert!(json.to_string().contains("-ada-2\""), "the book's own columns are missing from {json}");
    assert!(json.to_string().contains("authors-"), "the author is missing from {json}");
    assert!(json.to_string().contains("-ada\""), "the book's author is missing from {json}");
}
