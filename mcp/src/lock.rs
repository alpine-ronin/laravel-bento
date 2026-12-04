use std::path::{Path, PathBuf};

use rmcp::schemars;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct LockFile {
    #[serde(default)]
    package: Vec<LockPackage>,
}

#[derive(Deserialize)]
struct LockPackage {
    name: String,
    version: String,
    source: Option<String>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct VersionReport {
    /// The Cargo.lock that was read.
    pub lock_file: String,
    /// Resolved version of the `laravel-rust` umbrella crate.
    pub laravel_rust: String,
    /// Every laravel-related package in the lock file, sorted by name.
    pub packages: Vec<PackageVersion>,
}

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct PackageVersion {
    pub name: String,
    pub version: String,
    /// Directory of the package sources in the local cargo registry, if downloaded.
    pub source_dir: Option<String>,
}

/// Finds the Cargo.lock that governs `project`: the first one in it or one of its parents,
/// so a workspace member resolves to the workspace lock.
pub fn find_lock(project: &Path) -> Option<PathBuf> {
    project
        .ancestors()
        .map(|dir| dir.join("Cargo.lock"))
        .find(|lock| lock.is_file())
}

fn is_laravel_package(name: &str) -> bool {
    name.starts_with("laravel-") || name.contains("-laravel-")
}

/// Returns `<registry>/src/<index>/<name>-<version>` for the first registry index that has it.
pub fn registry_source_dir(cargo_home: &Path, name: &str, version: &str) -> Option<PathBuf> {
    let indexes = std::fs::read_dir(cargo_home.join("registry").join("src")).ok()?;
    indexes
        .filter_map(Result::ok)
        .map(|index| index.path().join(format!("{name}-{version}")))
        .find(|dir| dir.is_dir())
}

pub fn version_report(project: &Path, cargo_home: &Path) -> Result<VersionReport, String> {
    let lock_path = find_lock(project).ok_or_else(|| {
        format!(
            "no Cargo.lock in {} or its parents; run `cargo generate-lockfile` in the project",
            project.display()
        )
    })?;
    let text = std::fs::read_to_string(&lock_path)
        .map_err(|e| format!("cannot read {}: {e}", lock_path.display()))?;
    let lock: LockFile =
        toml::from_str(&text).map_err(|e| format!("cannot parse {}: {e}", lock_path.display()))?;

    let mut packages: Vec<PackageVersion> = lock
        .package
        .into_iter()
        // No source: the project's own crates, even when named like the framework's.
        .filter(|p| p.source.is_some() && is_laravel_package(&p.name))
        .map(|p| {
            let source_dir = p
                .source
                .as_deref()
                .filter(|s| s.starts_with("registry+") || s.starts_with("sparse+"))
                .and_then(|_| registry_source_dir(cargo_home, &p.name, &p.version))
                .map(|dir| dir.display().to_string());
            PackageVersion {
                name: p.name,
                version: p.version,
                source_dir,
            }
        })
        .collect();
    packages.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.version.cmp(&b.version)));

    let laravel_rust = packages
        .iter()
        .find(|p| p.name == "laravel-rust")
        .map(|p| p.version.clone())
        .ok_or_else(|| format!("{} does not depend on laravel-rust", lock_path.display()))?;

    Ok(VersionReport {
        lock_file: lock_path.display().to_string(),
        laravel_rust,
        packages,
    })
}

/// `$CARGO_HOME`, or `.cargo` in the home directory (`%USERPROFILE%` on Windows).
pub fn default_cargo_home() -> PathBuf {
    std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|home| PathBuf::from(home).join(".cargo"))
        })
        .unwrap_or_else(|| PathBuf::from(".cargo"))
}
