use laravel::prelude::*;

use crate::http::handlers::{subscribers, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.post("/subscribe", subscribers::store);

    route.fallback(async || laravel::abort(404));
}
