use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{library, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/authors/{author}/books", library::author_books);
    route.get("/books/{book}", library::show_book);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
