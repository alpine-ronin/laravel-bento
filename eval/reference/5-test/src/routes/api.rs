use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct Contact {
    #[validate(required)]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, min_length(10))]
    message: String,
}

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/status", async || Json(json!({ "status": "ok" })));
    route.post("/contact", contact);

    route.fallback(async || laravel::abort(404));
}

async fn contact(Valid(form): Valid<Contact>) -> (StatusCode, Json<Contact>) {
    (StatusCode::CREATED, Json(form))
}
