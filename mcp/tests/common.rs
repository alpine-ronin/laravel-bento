use std::path::PathBuf;

/// The eval's base project, pinned to the kit's target laravel-rust.
pub fn project() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../eval/base")
}

/// A cargo home whose registry holds only `laravel-rust-0.2.0`, so tests do not depend on what
/// the machine has downloaded.
#[allow(dead_code, reason = "not every test binary uses every helper")]
pub fn fake_cargo_home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(
        home.path()
            .join("registry/src/index.test/laravel-rust-0.2.0"),
    )
    .unwrap();
    home
}
