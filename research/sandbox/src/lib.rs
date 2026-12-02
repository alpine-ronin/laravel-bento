use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.web(web).health("/up");
    })
}

fn web(route: &mut Router) {
    route.get("/", async || "hello from laravel-rust");
}
