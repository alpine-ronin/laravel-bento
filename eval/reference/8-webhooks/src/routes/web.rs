use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{hooks, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .any("/hooks/{*path}", hooks::receive)
        .without_middleware::<PreventRequestForgery>();
    route.prefix("/admin").middleware(Authenticate).group(|route| {
        route.get("/hooks", hooks::index);
        route.delete("/hooks/{call}", hooks::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
