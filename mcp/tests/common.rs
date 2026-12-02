use std::path::PathBuf;

pub fn sandbox() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../research/sandbox")
}

/// A cargo home whose registry holds only `laravel-rust-0.1.4`, so tests do not depend on what
/// the machine has downloaded.
#[allow(dead_code, reason = "not every test binary uses every helper")]
pub fn fake_cargo_home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(
        home.path()
            .join("registry/src/index.test/laravel-rust-0.1.4"),
    )
    .unwrap();
    home
}
