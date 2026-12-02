use laravel::prelude::*;

use crate::models::{Author, Book};

pub async fn author_books(mut author: Author) -> laravel::Result<Json<Vec<Book>>> {
    author.load(Author::books).await?;
    Ok(Json(author.books.to_vec()))
}

pub async fn show_book(Params(id): Params<i64>) -> laravel::Result<Json<Book>> {
    Ok(Json(Book::query().with(Book::author).find_or_fail(id).await?))
}
