use laravel::prelude::*;

use crate::http::handlers::{orders, register, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.post("/register", register::store);
    route.post("/orders", orders::store);

    route.fallback(async || laravel::abort(404));
}
