use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub mod database;
pub mod http;
pub mod models;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.web(web).api(api).health("/up");
        })
        .with_migrations(database::migrations::all())
}

fn web(route: &mut Router) {
    route.get("/", async || "hello from laravel-rust");
}

fn api(route: &mut Router) {
    route.prefix("/posts", http::posts::routes);
}
