use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::rates;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/rates/{currency}", rates::show);
    route.post("/rates/{currency}/links", rates::share);
}
