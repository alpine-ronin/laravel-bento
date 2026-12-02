use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{posts, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/posts", posts::index);
    route.post("/posts", posts::store);
    route.get("/posts/{post}", posts::show);
    route.put("/posts/{post}", posts::update);
    route.delete("/posts/{post}", posts::destroy);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
