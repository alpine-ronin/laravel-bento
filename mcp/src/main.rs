use std::path::PathBuf;

use bento_mcp::{Bento, lock::default_cargo_home};
use rmcp::ServiceExt;

const USAGE: &str = "usage: bento-mcp [--project <dir>]\n\nMCP server on stdio. The project defaults to the current directory.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut project = std::env::current_dir()?;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--project" => project = PathBuf::from(args.next().ok_or(USAGE)?),
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unknown argument `{arg}`\n{USAGE}").into()),
        }
    }

    let project = project
        .canonicalize()
        .map_err(|e| format!("project directory {}: {e}", project.display()))?;
    Bento::new(project, default_cargo_home())
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
