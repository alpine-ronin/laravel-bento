use std::path::{Path, PathBuf};

use bento_mcp::{Bento, init, lock::default_cargo_home};
use rmcp::ServiceExt;

/// Set by the release workflow from the tag (`v0.2.0` → `0.2.0`), `dev-main` for edge builds.
const VERSION: &str = match option_env!("BENTO_BUILD_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

const USAGE: &str = "usage:
  bento-mcp [--project <dir>]   MCP server on stdio (project: the current directory by default)
  bento-mcp init [<dir>]        install the traps skill and rules into a project, print the MCP setup
  bento-mcp --version";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut project = std::env::current_dir()?;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--project" => project = PathBuf::from(args.next().ok_or(USAGE)?),
            "init" => {
                let dir = args.next().map_or(project, PathBuf::from);
                if let Some(extra) = args.next() {
                    return Err(format!("unexpected argument `{extra}`\n{USAGE}").into());
                }
                return run_init(&dir);
            }
            "-V" | "--version" => {
                println!(
                    "bento-mcp {VERSION} (laravel-rust {})",
                    init::TARGET_LARAVEL_RUST
                );
                return Ok(());
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unknown argument `{arg}`\n{USAGE}").into()),
        }
    }

    let project = canonical(&project)?;
    Bento::new(project, default_cargo_home())
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}

fn canonical(dir: &Path) -> Result<PathBuf, String> {
    dir.canonicalize()
        .map_err(|e| format!("project directory {}: {e}", dir.display()))
}

fn run_init(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let project = canonical(dir)?;
    let report = init::init(&project)?;
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    for action in &report.actions {
        println!("{action}");
    }
    if report.has_official_skills {
        println!(
            "\nThe official skills are in .agents/skills; Claude Code reads .claude/skills. To use them there too:\n  cp -R .agents/skills/* .claude/skills/"
        );
    }

    let exe = std::env::current_exe()?;
    // Windows paths would otherwise start with \\?\, which some clients do not accept.
    let exe = exe.canonicalize().unwrap_or(exe);
    let exe = exe.display().to_string();
    let exe = exe.strip_prefix(r"\\?\").unwrap_or(&exe);
    println!(
        "\nMCP server, from {}:\n  cargo fetch\n  claude mcp add bento -- \"{exe}\"\nCursor, in .cursor/mcp.json:\n  {{ \"mcpServers\": {{ \"bento\": {{ \"command\": {exe:?}, \"args\": [\"--project\", \"${{workspaceFolder}}\"] }} }} }}",
        project.display()
    );
    Ok(())
}
