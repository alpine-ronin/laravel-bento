pub mod lock;

use std::path::PathBuf;

use rmcp::{ServerHandler, handler::server::wrapper::Json, tool, tool_handler, tool_router};

#[derive(Debug, Clone)]
pub struct Bento {
    project: PathBuf,
    cargo_home: PathBuf,
}

impl Bento {
    pub fn new(project: PathBuf, cargo_home: PathBuf) -> Self {
        Self {
            project,
            cargo_home,
        }
    }
}

#[tool_router]
impl Bento {
    #[tool(
        description = "Read the project's Cargo.lock and return the resolved laravel-rust version and the version of every laravel-rust sub-crate, with where its sources are in the local cargo registry. Call it before writing laravel-rust code: the API changes between 0.x releases."
    )]
    fn laravel_rust_version(&self) -> Result<Json<lock::VersionReport>, String> {
        lock::version_report(&self.project, &self.cargo_home).map(Json)
    }
}

#[tool_handler(
    name = "bento-mcp",
    instructions = "Version-accurate laravel-rust facts read from the project's Cargo.lock and the crate sources in the local cargo registry. Read-only, no network."
)]
impl ServerHandler for Bento {}
