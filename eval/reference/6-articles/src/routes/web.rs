use laravel::prelude::*;

use crate::http::handlers::{articles, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/articles", articles::index);
    route.post("/articles", articles::store);
    route.get("/articles/{article}", articles::show);
    route.put("/articles/{article}", articles::update);
    route.delete("/articles/{article}", articles::destroy);
    route.post("/articles/{article}/publish", articles::publish);

    route.fallback(async || laravel::abort(404));
}
