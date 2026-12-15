//! `check_traps` against the kit's own Markdown: each `compile_fail` block whose trap is
//! detectable gets the expected warning, and no other Rust block of `skills/` or `rules/` gets any.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use bento_mcp::traps::{self, Warning};

/// (skill file, trap number, expected rule) for the `compile_fail` blocks.
const EXPECTED: &[(&str, u32, &str)] = &[
    ("auth.md", 1, "auth-facade"),
    ("auth.md", 2, "password-string"),
    ("auth.md", 3, "password-hash-serde"),
    ("auth.md", 6, "hash-not-awaited"),
    ("auth.md", 7, "auth-facade"),
    ("bootstrap.md", 1, "laravel-rust-path"),
    ("bootstrap.md", 2, "async-trait"),
    ("bootstrap.md", 3, "sync-service-factory"),
    ("bootstrap.md", 4, "section-default"),
    ("bootstrap.md", 5, "once-borrowed-args"),
    ("cli.md", 1, "clap-direct"),
    ("cli.md", 3, "table-vec-rows"),
    ("errors.md", 1, "std-result"),
    ("errors.md", 4, "string-error"),
    ("migrations.md", 1, "migration-trait"),
    ("migrations.md", 4, "modifier-after-constrained"),
    ("migrations.md", 5, "timestamps-modifier"),
    ("migrations.md", 7, "migrations-expression"),
    ("migrations.md", 8, "any-database-types"),
    ("orm.md", 1, "model-std-derives"),
    ("orm.md", 2, "where-chain"),
    ("orm.md", 3, "create-slice"),
    ("orm.md", 4, "update-not-mut"),
    ("orm.md", 5, "relation-method"),
    ("orm.md", 7, "path-extractor"),
    ("orm.md", 8, "column-attr"),
    ("orm.md", 9, "field-named-method"),
    ("orm.md", 10, "hooks-without-flag"),
    ("queues.md", 1, "impl-job"),
    ("queues.md", 3, "job-handle-args"),
    ("requests.md", 1, "validator-facade"),
    ("requests.md", 2, "php-rule-names"),
    ("requests.md", 3, "valid-without-authorization"),
    ("requests.md", 4, "json-deserialize-only"),
    ("requests.md", 5, "response-json"),
    ("requests.md", 6, "session-result"),
    ("routing.md", 1, "path-extractor"),
    ("routing.md", 3, "body-extractor-not-last"),
    ("routing.md", 4, "route-name"),
    ("routing.md", 6, "middleware-next"),
    ("testing.md", 1, "test-client"),
    ("testing.md", 2, "acting-as-app"),
    ("views.md", 1, "view-with"),
    ("views.md", 2, "view-imports"),
    ("views.md", 4, "inertia-closure-move"),
];

/// `compile_fail` blocks whose trap is not visible in the text.
const UNDETECTABLE: &[(&str, u32)] = &[
    // `?` on an `Option` in a `laravel::Result` function: needs the types.
    ("errors.md", 3),
    // An `i32` status passed to `abort`: needs the types.
    ("errors.md", 5),
];

/// Traps only seen at run time or in prose: one snippet each.
const SNIPPETS: &[(&str, &str)] = &[
    (
        "schema-facade",
        "Schema::create(\"posts\", |table| { table.id(); });",
    ),
    (
        "schema-not-awaited",
        "tx.schema().create(\"posts\", |table| { table.id(); });",
    ),
    (
        "framework-tables",
        "sqlx::query(\"CREATE TABLE jobs (id INTEGER)\");",
    ),
    (
        "framework-tables",
        "tx.schema().create(\"failed_jobs\", |t| { t.id(); }).await?;",
    ),
    (
        "model-derive",
        "#[derive(Debug, Model)]\npub struct Post { pub id: i64 }",
    ),
    (
        "sqlx",
        "#[derive(sqlx::FromRow)]\npub struct Post { pub id: i64 }",
    ),
    (
        "any-database-types",
        "let connection = db::default_connection_for::<Postgres>()?;",
    ),
    ("api-prefix", "route.get(\"/api/status\", status);"),
    ("route-name", "let url = route(\"posts.show\", post.id);"),
    ("route-facade", "Route::get(\"/\", home);"),
    (
        "rule-string",
        "let rules = [(\"title\", \"required|max:255\")];",
    ),
    (
        "abort-statement",
        "if !allowed {\n    laravel::abort(403);\n}",
    ),
    (
        "tokio-spawn",
        "tokio::spawn(async move { job.dispatch().await });",
    ),
    ("dd", "dd!(post);"),
    ("other-facade", "Log::info(\"saved\");"),
    ("other-facade", "let value = Cache::get(\"key\");"),
    ("auth-by-hand", "session.put(\"user_id\", user.id);"),
    ("auth-not-awaited", "auth.login(&user);"),
    (
        "dispatch-not-awaited",
        "SendWelcomeEmail { id }.dispatch();",
    ),
    (
        "dispatch-not-awaited",
        "let _ = queue::dispatch(SendWelcomeEmail { id });",
    ),
    ("fake-dropped", "let _ = queue::fake();"),
    ("fake-dropped", "mail::fake();"),
    (
        "db-assert-not-awaited",
        "app.assert_database_has(\"posts\", json!({ \"title\": \"x\" }));",
    ),
    (
        "signature-string",
        "const SIGNATURE: &str = \"x\";\nlet signature = \"posts:publish {id}\";",
    ),
    (
        "process-unchecked",
        "process::run([\"git\", \"pull\"]).await?;",
    ),
    (
        "tokio-main",
        "#[tokio::main]\nasync fn main() { app::configure().run() }",
    ),
];

struct Block {
    file: PathBuf,
    line: usize,
    trap: Option<u32>,
    compile_fail: bool,
    code: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("md" | "mdc")
        ) {
            out.push(path);
        }
    }
}

/// Rust blocks of one file, with the `### N.` trap heading they sit under.
fn blocks(path: &Path) -> Vec<Block> {
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut trap = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(rest) = line.strip_prefix("### ") {
            trap = rest.split('.').next().and_then(|n| n.parse().ok());
        } else if line.starts_with("## ") {
            trap = None;
        }
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        let ticks = trimmed.bytes().take_while(|&c| c == b'`').count();
        if ticks >= 3 && trimmed[ticks..].starts_with("rust") {
            let info = &trimmed[ticks + 4..];
            let fence = &trimmed[..ticks];
            let start = i + 1;
            let mut code = String::new();
            i += 1;
            while !lines[i].trim().starts_with(fence) {
                code.push_str(lines[i].get(indent..).unwrap_or(lines[i].trim_start()));
                code.push('\n');
                i += 1;
            }
            out.push(Block {
                file: path.to_path_buf(),
                line: start,
                trap,
                compile_fail: info.split(',').any(|w| w.trim() == "compile_fail"),
                code,
            });
        }
        i += 1;
    }
    out
}

fn all_blocks() -> Vec<Block> {
    let mut files = Vec::new();
    markdown_files(&root().join("skills"), &mut files);
    markdown_files(&root().join("rules"), &mut files);
    files.sort();
    let blocks: Vec<Block> = files.iter().flat_map(|f| blocks(f)).collect();
    assert!(blocks.len() > 100, "found {} blocks", blocks.len());
    blocks
}

fn describe(block: &Block, warnings: &[Warning]) -> String {
    let found: Vec<String> = warnings
        .iter()
        .map(|w| format!("{} (line {}: {})", w.rule, w.line, w.code))
        .collect();
    format!(
        "{}:{}: {}\n{}",
        block
            .file
            .strip_prefix(root())
            .unwrap_or(&block.file)
            .display(),
        block.line,
        found.join("; "),
        block.code
    )
}

#[test]
fn every_detectable_compile_fail_block_is_caught() {
    let mut failures = Vec::new();
    let mut used = HashSet::new();
    let blocks = all_blocks();
    for block in blocks.iter().filter(|b| b.compile_fail) {
        let name = block.file.file_name().unwrap().to_str().unwrap();
        let trap = block
            .trap
            .expect("compile_fail block outside a numbered trap");
        if UNDETECTABLE.contains(&(name, trap)) {
            continue;
        }
        let Some(&(_, _, rule)) = EXPECTED.iter().find(|(f, t, _)| *f == name && *t == trap) else {
            failures.push(format!(
                "{name} trap {trap}: no expectation, add it to EXPECTED or UNDETECTABLE"
            ));
            continue;
        };
        used.insert((name, trap));
        let report = traps::check(&block.code);
        if !report.warnings.iter().any(|w| w.rule == rule) {
            failures.push(format!(
                "expected {rule}: {}",
                describe(block, &report.warnings)
            ));
        }
    }
    for (f, t, rule) in EXPECTED {
        if !used.contains(&(*f, *t)) {
            failures.push(format!(
                "{f} trap {t} ({rule}): no compile_fail block there"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn no_good_block_gets_a_warning() {
    let failures: Vec<String> = all_blocks()
        .iter()
        .filter(|b| !b.compile_fail)
        .filter_map(|b| {
            let report = traps::check(&b.code);
            (!report.warnings.is_empty()).then(|| describe(b, &report.warnings))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn run_time_traps_are_caught() {
    let failures: Vec<String> = SNIPPETS
        .iter()
        .filter(|(rule, code)| !traps::check(code).warnings.iter().any(|w| w.rule == *rule))
        .map(|(rule, code)| format!("expected {rule}: {code}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_trap_is_tested() {
    let tested: HashSet<&str> = EXPECTED
        .iter()
        .map(|(_, _, r)| *r)
        .chain(SNIPPETS.iter().map(|(r, _)| *r))
        .collect();
    let untested: Vec<&str> = traps::trap_ids()
        .filter(|id| !tested.contains(id))
        .collect();
    assert!(untested.is_empty(), "untested traps: {untested:?}");
}

#[test]
fn awaited_calls_and_comments_are_quiet() {
    let code = r#"
// Auth::attempt(&email, &password) is PHP.
let text = "Hash::check is not a thing";
SendWelcomeEmail { id }.dispatch().await?;
auth.attempt(&credentials).await?;
if laravel::hash::check(plain, hash).await? { return Ok(()); }
tx.schema().create("posts", |table| { table.id(); }).await?;
let queue = queue::fake();
return Err(laravel::abort(403));
"#;
    let report = traps::check(code);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
}

#[test]
fn warning_points_at_the_line() {
    let report = traps::check(
        "use laravel::prelude::*;\n\npub async fn status() -> Result<String> {\n    Ok(String::new())\n}\n",
    );
    let w = &report.warnings[0];
    assert_eq!((w.rule.as_str(), w.line), ("std-result", 3));
    assert_eq!(w.code, "pub async fn status() -> Result<String> {");
    assert_eq!(w.read, "laravel-rust-traps/errors.md, trap 1");
    assert_eq!(report.checked, traps::trap_ids().count());
}
