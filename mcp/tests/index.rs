mod common;

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use bento_mcp::Bento;
use bento_mcp::index::{Index, Kind, Symbol};
use bento_mcp::lock::default_cargo_home;

/// The index of the base project's laravel-rust 0.5.0, read from the machine's cargo registry
/// (`cargo fetch` in `eval/base` downloads it).
fn index() -> Arc<Index> {
    static INDEX: OnceLock<Arc<Index>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let started = Instant::now();
            let index = Bento::new(common::project(), default_cargo_home())
                .index()
                .expect("run `cargo fetch` in eval/base");
            eprintln!(
                "cold build: {:?}, {} items",
                started.elapsed(),
                index.item_count()
            );
            index
        })
        .clone()
}

fn first(query: &str) -> Symbol {
    let mut lookup = index().lookup(query, 10);
    assert!(
        !lookup.matches.is_empty(),
        "nothing for {query}: {lookup:?}"
    );
    lookup.matches.remove(0)
}

#[test]
fn indexes_every_file() {
    assert_eq!(index().problems, Vec::<String>::new());
    assert_eq!(index().laravel_rust, "0.5.0");
}

#[test]
fn finds_a_trait_through_its_reexport() {
    let model = first("laravel::model::Model");
    assert_eq!(model.kind, Kind::Trait);
    assert_eq!(model.paths, ["laravel::model::Model"]);
    assert_eq!(model.defined_in, "laravel_rust_database::model::Model");
    assert!(
        model
            .location
            .ends_with("laravel-rust-database-0.5.0/src/model/mod.rs:109"),
        "{}",
        model.location
    );
    assert!(
        model.signature.starts_with("pub trait Model:"),
        "{}",
        model.signature
    );
    assert!(
        model
            .doc
            .starts_with("A struct whose values are rows of a table.")
    );

    let by_path = index().lookup("laravel::model::Model", 10);
    assert_eq!(by_path.total, 1);
}

#[test]
fn finds_a_proc_macro_with_the_reexport_doc() {
    let create = first("create!");
    assert_eq!(create.kind, Kind::Macro);
    assert_eq!(create.paths, ["laravel::model::create"]);
    assert!(create.doc.starts_with("Creates models with struct syntax."));

    let model = first("#[model]");
    assert_eq!(model.kind, Kind::AttributeMacro);
    assert_eq!(model.paths, ["laravel::model::model"]);
    // The doc lists the methods the macro generates, which the index cannot see.
    assert!(model.doc.contains("the methods `query`, `all`, `find`"));
}

#[test]
fn finds_every_path_of_a_struct() {
    let valid = first("Valid");
    assert_eq!(valid.kind, Kind::Struct);
    for path in ["laravel::validation::Valid", "laravel::prelude::Valid"] {
        assert!(
            valid.paths.iter().any(|p| p == path),
            "{path} not in {:?}",
            valid.paths
        );
    }
    assert_eq!(
        valid.signature,
        "pub struct Valid<T: ValidatesRequest>(pub T);"
    );
    assert!(valid.members.contains(&"into_inner".to_string()));
}

#[test]
fn finds_items_that_local_macros_declare() {
    let belongs_to = first("BelongsTo");
    assert_eq!(belongs_to.kind, Kind::Struct);
    assert_eq!(belongs_to.paths, ["laravel::model::BelongsTo"]);
    assert!(
        belongs_to.signature.starts_with("single! { BelongsTo }"),
        "{}",
        belongs_to.signature
    );
    assert!(
        belongs_to
            .doc
            .starts_with("A model that this model refers to with a foreign key")
    );

    let many = first("BelongsToMany");
    assert!(
        many.signature.starts_with("list! { BelongsToMany<J> }"),
        "{}",
        many.signature
    );

    let config = first("laravel::config::Config");
    assert_eq!(config.kind, Kind::Struct);
    assert!(
        config.signature.starts_with("pub struct Config"),
        "{}",
        config.signature
    );
    assert!(config.doc.starts_with("The application's configuration."));

    let put = first("laravel::storage::put");
    assert_eq!(put.kind, Kind::Fn);
    assert!(
        put.signature
            .contains("fn put(path: &str, contents: impl Contents) -> Result<()>"),
        "{}",
        put.signature
    );
}

#[test]
fn finds_methods_by_name_and_by_owner() {
    let query = index().lookup("query", 10);
    assert!(query.total > 10, "{}", query.total);
    assert!(
        query.matches.iter().any(|m| m.kind == Kind::Method
            && m.paths.iter().any(|p| p == "laravel::http::Request::query"))
    );

    let paginate = index().lookup("Builder::paginate", 10);
    assert_eq!(
        paginate.total, 2,
        "one for model queries, one for table queries"
    );
    for symbol in &paginate.matches {
        assert_eq!(symbol.kind, Kind::Method);
        assert_eq!(symbol.paths[0], "laravel::db::Builder::paginate");
        assert!(
            symbol.signature.contains("fn paginate"),
            "{}",
            symbol.signature
        );
    }
}

#[test]
fn suggests_close_names_for_an_unknown_one() {
    let lookup = index().lookup("Modle", 10);
    assert_eq!(lookup.total, 0);
    assert!(
        lookup.suggestions.contains(&"Model".to_string()),
        "{:?}",
        lookup.suggestions
    );

    let wrong_module = index().lookup("laravel::http::Model", 10);
    assert_eq!(wrong_module.total, 0);
    assert_eq!(
        wrong_module.suggestions,
        ["laravel::ai::Model", "laravel::model::Model"]
    );
}

#[test]
fn lists_a_module() {
    let listing = index().list_module("laravel::model").unwrap();
    let find = |name: &str, kind: Kind| {
        listing
            .entries
            .iter()
            .find(|e| e.name == name && e.kind == kind)
            .unwrap_or_else(|| panic!("{name} ({kind:?}) missing"))
    };
    assert_eq!(find("Model", Kind::Trait).path, "laravel::model::Model");
    find("create", Kind::Macro);
    find("model", Kind::AttributeMacro);
    find("BelongsTo", Kind::Struct);
    assert!(listing.entries.iter().all(|e| !e.name.starts_with("__")));
    assert!(
        listing
            .entries
            .iter()
            .all(|e| !(e.name == "model" && e.kind == Kind::Module)),
        "private module of the macro crate leaked"
    );

    let root = index().list_module("laravel").unwrap();
    let modules = root
        .entries
        .iter()
        .filter(|e| e.kind == Kind::Module)
        .count();
    assert_eq!(
        modules, 49,
        "the `pub mod`s of laravel-rust-0.5.0/src/lib.rs:86-140"
    );
    assert_eq!(
        index().list_module("model").unwrap().module,
        "laravel::model"
    );

    let unknown = index().list_module("laravel::modle").unwrap_err();
    assert!(unknown.contains("laravel::model"), "{unknown}");
}

#[test]
fn lookups_are_fast_once_built() {
    let index = index();
    for query in ["Model", "query", "Builder::paginate", "Modle", "create!"] {
        let started = Instant::now();
        index.lookup(query, 10);
        let elapsed = started.elapsed();
        eprintln!("lookup {query}: {elapsed:?}");
        assert!(elapsed < Duration::from_millis(50), "{query}: {elapsed:?}");
    }
}
