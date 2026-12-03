//! `bento-mcp init`: writes the kit's skill and rules, compiled into the binary, into a project.

use std::fs;
use std::path::Path;

use crate::lock;

/// The `laravel-rust` version every embedded code block was compile-checked against.
pub const TARGET_LARAVEL_RUST: &str = "0.1.4";

/// Present in every rules file the kit generates: a file without it belongs to the user.
const MARKER: &str = "Generated from skills/laravel-rust-traps by scripts/gen_rules.py";

const SKILL_DIR: &str = ".claude/skills/laravel-rust-traps";

macro_rules! skill_files {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../../skills/laravel-rust-traps/", $name)))),*]
    };
}

/// Every file of `skills/laravel-rust-traps/` (a test checks the list against the directory).
pub const SKILL: &[(&str, &str)] = skill_files!(
    "SKILL.md",
    "auth.md",
    "bootstrap.md",
    "cli.md",
    "errors.md",
    "migrations.md",
    "orm.md",
    "queues.md",
    "requests.md",
    "routing.md",
    "testing.md",
    "views.md",
);

const ROOT_RULES: &[(&str, &str)] = &[
    ("AGENTS.md", include_str!("../../rules/AGENTS.md")),
    ("CLAUDE.md", include_str!("../../rules/CLAUDE.md")),
];

const CURSOR_RULE: (&str, &str) = (
    ".cursor/rules/laravel-rust.mdc",
    include_str!("../../rules/cursor/laravel-rust.mdc"),
);

#[derive(Debug, Default)]
pub struct InitReport {
    /// One line per file or directory written or left alone.
    pub actions: Vec<String>,
    pub warnings: Vec<String>,
    /// The project ships the official skills in `.agents/skills/`.
    pub has_official_skills: bool,
}

/// Installs the skill in `.claude/skills/`, the rules at the project root (only over a file the kit wrote) and the
/// Cursor rule. Running it again gives the same tree.
pub fn init(project: &Path) -> Result<InitReport, String> {
    let manifest = project.join("Cargo.toml");
    let manifest_text = fs::read_to_string(&manifest)
        .map_err(|e| format!("{}: {e}; run init in a Cargo project", manifest.display()))?;

    let mut report = InitReport::default();
    if !manifest_text.contains("laravel-rust") {
        report.warnings.push(format!(
            "{} does not depend on laravel-rust",
            manifest.display()
        ));
    }
    if let Ok(versions) = lock::version_report(project, &lock::default_cargo_home())
        && versions.laravel_rust != TARGET_LARAVEL_RUST
    {
        report.warnings.push(format!(
            "the project locks laravel-rust {}, the kit is checked against {TARGET_LARAVEL_RUST}",
            versions.laravel_rust
        ));
    }

    // The skill directory belongs to the kit: replaced whole, so a file dropped from the kit does not linger.
    let skill_dir = project.join(SKILL_DIR);
    if skill_dir.exists() {
        fs::remove_dir_all(&skill_dir).map_err(|e| format!("{}: {e}", skill_dir.display()))?;
    }
    for (name, content) in SKILL {
        write(&skill_dir.join(name), content)?;
    }
    report.actions.push(format!("skill    {SKILL_DIR}/"));

    for (name, content) in ROOT_RULES {
        let dest = project.join(name);
        let ours = match fs::read_to_string(&dest) {
            Ok(existing) => existing.contains(MARKER),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
            Err(e) => return Err(format!("{}: {e}", dest.display())),
        };
        if ours {
            write(&dest, content)?;
            report.actions.push(format!("rules    {name}"));
        } else {
            report.actions.push(format!(
                "skipped  {name}: yours, not written by bento (the skill covers the same traps)"
            ));
        }
    }

    let (cursor_path, cursor_rule) = CURSOR_RULE;
    write(&project.join(cursor_path), cursor_rule)?;
    report.actions.push(format!("rules    {cursor_path}"));

    report.has_official_skills = project.join(".agents/skills").is_dir();
    Ok(report)
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}
