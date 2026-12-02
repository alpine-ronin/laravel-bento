use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{newsletter, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.post("/newsletter/subscribe", newsletter::subscribe);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
