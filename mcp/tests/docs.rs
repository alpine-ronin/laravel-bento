mod common;

use std::sync::{Arc, OnceLock};

use bento_mcp::Bento;
use bento_mcp::docs::{DocHit, Docs};
use bento_mcp::lock::default_cargo_home;

/// The docs of the sandbox's laravel-rust 0.1.4, read from the machine's cargo registry
/// (`cargo fetch` in `research/sandbox` downloads it).
fn docs() -> Arc<Docs> {
    static DOCS: OnceLock<Arc<Docs>> = OnceLock::new();
    DOCS.get_or_init(|| {
        Bento::new(common::sandbox(), default_cargo_home())
            .docs()
            .expect("run `cargo fetch` in research/sandbox")
    })
    .clone()
}

fn first(query: &str) -> DocHit {
    let mut search = docs().search(query, 5).unwrap();
    assert_eq!(search.laravel_rust, "0.1.4");
    assert!(!search.results.is_empty(), "nothing for {query}");
    search.results.remove(0)
}

#[test]
fn route_model_binding() {
    let hit = first("route model binding");
    assert_eq!(hit.file, "docs/models.md");
    assert_eq!(hit.heading, "Database: Models > Route model binding");
    assert_eq!(hit.line, 761);
    assert_eq!(
        hit.url,
        "https://laravel.com/rust/docs/models#route-model-binding"
    );
    assert!(hit.text.contains("```rust"), "{}", hit.text);
}

#[test]
fn migration() {
    let hit = first("migration");
    assert_eq!(hit.file, "docs/migrations.md");
}

#[test]
fn fake_queue() {
    let hit = first("fake queue");
    assert_eq!(hit.heading, "Queues > Testing > Faking the queue");
    assert_eq!(
        hit.url,
        "https://laravel.com/rust/docs/queues#faking-the-queue"
    );
}

#[test]
fn heading_without_anchor_links_to_the_previous_one() {
    let hit = first("attaching in-memory bytes uploads");
    assert_eq!(
        hit.heading,
        "Mail > Attachments > Attaching in-memory bytes and uploads"
    );
    assert!(
        hit.url.starts_with("https://laravel.com/rust/docs/mail#"),
        "{}",
        hit.url
    );
}

#[test]
fn skips_the_navigation_page_and_code_headings() {
    let search = docs().search("documentation", 20).unwrap();
    assert!(
        search
            .results
            .iter()
            .all(|h| h.file != "docs/documentation.md")
    );
    let search = docs().search("model", 20).unwrap();
    assert!(search.results.iter().all(|h| !h.heading.contains("#[")));
}

#[test]
fn long_sections_are_cut_and_later_hits_are_snippets() {
    let search = docs().search("validation rules", 5).unwrap();
    assert_eq!(search.results.len(), 5);
    assert!(
        search
            .results
            .iter()
            .all(|h| h.text.chars().count() <= 3001)
    );
    assert!(
        search.results[3..]
            .iter()
            .all(|h| h.text.chars().count() <= 301)
    );
}

#[test]
fn rejects_a_query_without_words() {
    assert!(docs().search(" :: ", 5).is_err());
}

#[test]
fn missing_docs_is_an_error() {
    let home = common::fake_cargo_home();
    let err = Bento::new(common::sandbox(), home.path().to_owned())
        .docs()
        .unwrap_err();
    assert!(err.contains("docs"), "{err}");
}
