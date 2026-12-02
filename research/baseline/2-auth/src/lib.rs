use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub mod http;
pub mod models;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(web).health("/up");
    })
}

fn web(route: &mut Router) {
    route.get("/", async || "hello from laravel-rust");
    route.post("/login", http::auth::login);
    route.post("/logout", http::auth::logout);
    route.get("/dashboard", http::auth::dashboard);
}
