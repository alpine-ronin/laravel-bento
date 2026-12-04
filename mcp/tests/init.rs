//! `bento-mcp init`: the embedded files match the repository, and installing is safe to repeat.

mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use bento_mcp::init::{self, SKILL, TARGET_LARAVEL_RUST};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A copy of the base project's manifest and lock, which lock the kit's target version: enough for `init`.
fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(
        common::project().join("Cargo.toml"),
        dir.path().join("Cargo.toml"),
    )
    .unwrap();
    let lock = fs::read_to_string(common::project().join("Cargo.lock")).unwrap();
    assert!(lock.contains(&format!(
        "name = \"laravel-rust\"\nversion = \"{TARGET_LARAVEL_RUST}\""
    )));
    fs::write(dir.path().join("Cargo.lock"), lock).unwrap();
    dir
}

/// Every file under `dir`, relative path → content.
fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(&current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let relative = path.strip_prefix(dir).unwrap().display().to_string();
                files.push((relative, fs::read(&path).unwrap()));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn embedded_skill_lists_every_file() {
    let on_disk: BTreeSet<String> = fs::read_dir(repo().join("skills/laravel-rust-traps"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    let embedded: BTreeSet<String> = SKILL.iter().map(|(name, _)| name.to_string()).collect();
    assert_eq!(embedded, on_disk);
}

#[test]
fn target_version_matches_kit_version() {
    let kit = fs::read_to_string(repo().join("KIT_VERSION.md")).unwrap();
    assert!(kit.contains(&format!("**{TARGET_LARAVEL_RUST}**")));
}

#[test]
fn installs_skill_and_rules_and_is_idempotent() {
    let dir = project();
    let report = init::init(dir.path()).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert!(!report.has_official_skills);

    let skill = dir.path().join(".claude/skills/laravel-rust-traps");
    for (name, _) in SKILL {
        assert_eq!(
            fs::read(skill.join(name)).unwrap(),
            fs::read(repo().join("skills/laravel-rust-traps").join(name)).unwrap(),
            "{name}"
        );
    }
    for (installed, source) in [
        ("AGENTS.md", "rules/AGENTS.md"),
        ("CLAUDE.md", "rules/CLAUDE.md"),
        (
            ".cursor/rules/laravel-rust.mdc",
            "rules/cursor/laravel-rust.mdc",
        ),
    ] {
        assert_eq!(
            fs::read(dir.path().join(installed)).unwrap(),
            fs::read(repo().join(source)).unwrap(),
            "{installed}"
        );
    }

    let first = tree(dir.path());
    fs::write(skill.join("removed-from-the-kit.md"), "old").unwrap();
    init::init(dir.path()).unwrap();
    assert_eq!(tree(dir.path()), first);
}

#[test]
fn leaves_the_users_own_rules_alone() {
    let dir = project();
    fs::write(dir.path().join("AGENTS.md"), "# Mine\n").unwrap();
    fs::create_dir(dir.path().join(".agents")).unwrap();
    fs::create_dir(dir.path().join(".agents/skills")).unwrap();

    let report = init::init(dir.path()).unwrap();
    assert_eq!(
        fs::read_to_string(dir.path().join("AGENTS.md")).unwrap(),
        "# Mine\n"
    );
    assert!(
        report
            .actions
            .iter()
            .any(|a| a.starts_with("skipped  AGENTS.md"))
    );
    assert!(report.actions.iter().any(|a| a == "rules    CLAUDE.md"));
    assert!(report.has_official_skills);
}

#[test]
fn warns_on_another_laravel_rust_version() {
    let dir = project();
    let lock = dir.path().join("Cargo.lock");
    let text = fs::read_to_string(&lock).unwrap().replace(
        &format!("name = \"laravel-rust\"\nversion = \"{TARGET_LARAVEL_RUST}\""),
        "name = \"laravel-rust\"\nversion = \"0.1.9\"",
    );
    fs::write(&lock, text).unwrap();
    let report = init::init(dir.path()).unwrap();
    assert_eq!(
        report.warnings,
        [format!(
            "the project locks laravel-rust 0.1.9, the kit is checked against {TARGET_LARAVEL_RUST}"
        )]
    );
}

#[test]
fn refuses_a_directory_without_cargo_toml() {
    let dir = tempfile::tempdir().unwrap();
    let error = init::init(dir.path()).unwrap_err();
    assert!(error.contains("Cargo.toml"), "{error}");
    assert!(tree(dir.path()).is_empty());
}

#[test]
fn binary_init_and_version() {
    let exe = env!("CARGO_BIN_EXE_bento-mcp");
    let version = Command::new(exe).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(
        String::from_utf8_lossy(&version.stdout)
            .contains(&format!("(laravel-rust {TARGET_LARAVEL_RUST})"))
    );

    let dir = project();
    let output = Command::new(exe)
        .arg("init")
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("claude mcp add bento -- "), "{stdout}");
    assert!(
        dir.path()
            .join(".claude/skills/laravel-rust-traps/SKILL.md")
            .is_file()
    );
}
