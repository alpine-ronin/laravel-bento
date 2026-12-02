use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use serde_json::{Value, json};

pub mod contact;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(web).api(api).health("/up");
    })
}

fn web(route: &mut Router) {
    route.get("/", async || "hello from laravel-rust");
}

fn api(route: &mut Router) {
    route.get("/api/status", async || Json(json!({ "status": "ok" })));
    route.post("/api/contact", async |Json(body): Json<Value>| match contact::validate(&body) {
        Ok(c) => (StatusCode::CREATED, Json(json!(c))).into_response(),
        Err(errors) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "The given data was invalid.", "errors": errors })),
        )
            .into_response(),
    });
}
