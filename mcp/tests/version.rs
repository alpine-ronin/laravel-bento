mod common;

use bento_mcp::lock::version_report;

#[test]
fn reads_the_project_lock() {
    let home = common::fake_cargo_home();
    let report = version_report(&common::project().join("src"), home.path()).unwrap();

    assert!(
        report.lock_file.ends_with("base/Cargo.lock"),
        "{}",
        report.lock_file
    );
    assert_eq!(report.laravel_rust, "0.2.0");
    let names: Vec<&str> = report.packages.iter().map(|p| p.name.as_str()).collect();
    for expected in [
        "laravel-rust",
        "laravel-rust-database",
        "laravel-rust-model-macros",
        "inertia-laravel-rust",
        "laravel-vite-rust",
    ] {
        assert!(
            names.contains(&expected),
            "{expected} missing from {names:?}"
        );
    }
    assert!(!names.contains(&"tokio"));
    assert!(
        !names.contains(&"laravel-rust-skeleton"),
        "the project itself"
    );

    let umbrella = report
        .packages
        .iter()
        .find(|p| p.name == "laravel-rust")
        .unwrap();
    assert!(
        umbrella
            .source_dir
            .as_deref()
            .unwrap()
            .ends_with("index.test/laravel-rust-0.2.0")
    );
    let database = report
        .packages
        .iter()
        .find(|p| p.name == "laravel-rust-database")
        .unwrap();
    assert_eq!(database.version, "0.2.0");
    assert_eq!(database.source_dir, None);
}

#[test]
fn missing_lock_is_an_error() {
    let project = tempfile::tempdir().unwrap();
    let home = common::fake_cargo_home();
    let error = version_report(project.path(), home.path()).unwrap_err();
    assert!(error.contains("no Cargo.lock"), "{error}");
}

#[test]
fn lock_without_laravel_rust_is_an_error() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(
        project.path().join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    let home = common::fake_cargo_home();
    let error = version_report(project.path(), home.path()).unwrap_err();
    assert!(error.contains("does not depend on laravel-rust"), "{error}");
}
