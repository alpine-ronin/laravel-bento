pub mod models;

use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use serde_json::json;

use models::{Author, Book};

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(web).health("/up");
    })
}

fn web(route: &mut Router) {
    route.get("/", async || "hello from laravel-rust");
    route.get("/authors/{author}/books", author_books);
    route.get("/books/{book}", show_book);
}

async fn author_books(Path(author): Path<i64>) -> Result<Response> {
    let Some(author) = Author::find(author).await? else {
        return Ok(Response::json(json!({ "message": "Not Found" })).status(404));
    };
    let books = author.books().await?;
    Ok(Response::json(books))
}

async fn show_book(Path(book): Path<i64>) -> Result<Response> {
    let Some(book) = Book::find(book).await? else {
        return Ok(Response::json(json!({ "message": "Not Found" })).status(404));
    };
    let author = book.author().await?;
    Ok(Response::json(json!({
        "id": book.id,
        "title": book.title,
        "author_id": book.author_id,
        "author": author,
    })))
}
