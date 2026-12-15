//! `check_traps`: textual heuristics for the traps listed in `skills/laravel-rust-traps`.
//!
//! The snippet is not parsed (agents send fragments that do not parse): comments are blanked, string
//! contents are blanked for the checks that look at code, and each check is a regex or a small scan
//! over brackets. False positives are possible; the tool description says so.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;
use rmcp::schemars;
use serde::Serialize;

/// What the tool cannot catch, returned with every report.
pub const LIMITS: &str = "Textual heuristics, no type checking: a warning can be a false positive, and no warning does not mean the code is right. Not caught: type-level mistakes (`?` on an `Option`, a status code that is not `u16`), relations read without `with`/`load`, migration files outside the registered directory or a missing `build.rs` rerun line, routes inside a group that is never applied, anything spread across files (a model checked without its struct in the snippet). Compile the code and read the skill file named in each warning.";

#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct TrapReport {
    /// Problems found, in source order.
    pub warnings: Vec<Warning>,
    /// Number of traps checked.
    pub checked: usize,
    pub limits: &'static str,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct Warning {
    /// Stable id of the trap.
    pub rule: String,
    /// 1-based line in the snippet.
    pub line: usize,
    /// The snippet's line, trimmed.
    pub code: String,
    pub problem: String,
    /// The laravel-rust way.
    pub fix: String,
    /// Skill file and trap to read.
    pub read: String,
}

struct Trap {
    id: &'static str,
    problem: &'static str,
    fix: &'static str,
    read: &'static str,
}

const fn trap(
    id: &'static str,
    problem: &'static str,
    fix: &'static str,
    read: &'static str,
) -> Trap {
    Trap {
        id,
        problem,
        fix,
        read,
    }
}

const TRAPS: &[Trap] = &[
    // migrations
    trap(
        "migration-trait",
        "There is no `Migration` trait and no `up`/`down`.",
        "One file `database/migrations/<ts>_<name>.rs` with `pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> { tx.schema().create(\"posts\", |table| { table.id(); }).await }`, registered with `laravel::db::migrations!(fn migrations = \"database/migrations\");` at module level and `.with_migrations(migrations())`.",
        "laravel-rust-traps/migrations.md, trap 1",
    ),
    trap(
        "schema-facade",
        "There is no `Schema` facade.",
        "`tx.schema().create(..).await` inside a migration's `migrate(tx)` function.",
        "laravel-rust-traps/migrations.md, trap 1",
    ),
    trap(
        "schema-not-awaited",
        "Schema calls are lazy futures: without `.await` nothing runs.",
        "`tx.schema().create(\"posts\", |table| { .. }).await?;`",
        "laravel-rust-traps/migrations.md, trap 3",
    ),
    trap(
        "modifier-after-constrained",
        "`.constrained()` / `.references(..)` return a foreign-key definition without column modifiers.",
        "Modifiers first: `table.foreign_id(\"editor_id\").nullable().constrained();`",
        "laravel-rust-traps/migrations.md, trap 4",
    ),
    trap(
        "timestamps-modifier",
        "`timestamps()` takes no column modifiers (its columns are already nullable).",
        "`table.timestamps();` (only `.precision(..)` exists).",
        "laravel-rust-traps/migrations.md, trap 5",
    ),
    trap(
        "framework-tables",
        "Framework tables (jobs, failed_jobs, sessions, cache) have the framework's own schema, not Laravel PHP's.",
        "A migration file holding only `laravel::queue::tables!();` (also `laravel::cache::tables!();`, `laravel::session::table!();`).",
        "laravel-rust-traps/migrations.md, trap 6",
    ),
    trap(
        "migrations-expression",
        "Since laravel-rust 0.2.0, `migrations!` is a module-level declaration, not an expression.",
        "`laravel::db::migrations!(fn migrations = \"database/migrations\");` at module level, then `.with_migrations(migrations())` (or `app.migrations().add(migrations())` in a service provider).",
        "laravel-rust-traps/migrations.md, trap 7",
    ),
    trap(
        "any-database-types",
        "Since laravel-rust 0.3.0, the database types have no `Any` prefix and connections no database type parameter.",
        "`laravel::db::Transaction`, `Connection`, `Query`, `Row`, `QueryResult`, `ResultSet`; `db::connection(name)` and `db::default_connection()`.",
        "laravel-rust-traps/migrations.md, trap 8",
    ),
    // orm
    trap(
        "model-derive",
        "There is no `Model` derive.",
        "`#[laravel::model::model] pub struct Post { pub id: i64, .. }`; the table defaults to the plural snake name.",
        "laravel-rust-traps/orm.md, trap 1",
    ),
    trap(
        "model-std-derives",
        "`#[model]` already derives `Clone`, `Debug` and `Serialize`: deriving them again is a conflict.",
        "`#[model]` alone, or derive only other traits.",
        "laravel-rust-traps/orm.md, trap 1",
    ),
    trap(
        "sqlx",
        "Models and queries do not use SQLx directly (`laravel::db::FromRow` is not SQLx's).",
        "`#[model]` structs and `Model::query()`; drop the direct `sqlx` dependency.",
        "laravel-rust-traps/orm.md, trap 1",
    ),
    trap(
        "where-chain",
        "No `where` methods and no column-name strings.",
        "Typed columns: `User::query().filter(User::email.eq(email)).first().await?`; combine with `&`, `|`, `!`.",
        "laravel-rust-traps/orm.md, trap 2",
    ),
    trap(
        "create-slice",
        "No `Model::create(&[(\"col\", v)])`: writes are macros over the struct's fields.",
        "`create!(Post { title, body }).await?`",
        "laravel-rust-traps/orm.md, trap 3",
    ),
    trap(
        "update-not-mut",
        "`update!` changes the model in place: its binding needs `mut`.",
        "`let mut post = ..; update!(post { title }).await?;`",
        "laravel-rust-traps/orm.md, trap 4",
    ),
    trap(
        "relation-method",
        "Relations are fields, not methods returning `has_many(..)`.",
        "`#[has_many] pub books: HasMany<Book>` / `#[belongs_to] pub author: BelongsTo<Author>` on the model, loaded with `with(..)` or `load(..)`.",
        "laravel-rust-traps/orm.md, trap 5",
    ),
    trap(
        "column-attr",
        "`#[column]` takes parentheses and `#[model(table)]` takes `=`.",
        "`#[column(\"post_title\")]`, `#[model(table = \"blog_posts\")]`.",
        "laravel-rust-traps/orm.md, trap 8",
    ),
    trap(
        "field-named-method",
        "A model field may not be named like a method `#[model]` generates (`update`, `delete`, `find`, `create`, `query`, `load`, `fill`, `refresh`, `is`).",
        "Rename the field and keep the column: `#[column(\"delete\")] pub marked_for_deletion: bool`.",
        "laravel-rust-traps/orm.md, trap 9",
    ),
    trap(
        "hooks-without-flag",
        "`impl Hooks` conflicts with the default impl unless the model opts in.",
        "`#[model(hooks)]` on the struct.",
        "laravel-rust-traps/orm.md, trap 10",
    ),
    // routing
    trap(
        "path-extractor",
        "There is no `Path<T>` extractor.",
        "Route model binding: `route.get(\"/posts/{post}\", show)` + `async fn show(post: Post)` (404 built in); a raw value: `Params(id): Params<i64>`.",
        "laravel-rust-traps/routing.md, trap 1",
    ),
    trap(
        "api-prefix",
        "If this is the routes file passed to `.api(..)`, the route is served at `/api/api/..` (a 404 at run time).",
        "`route.get(\"/status\", ..)`: `.api(..)` already adds `/api`.",
        "laravel-rust-traps/routing.md, trap 2",
    ),
    trap(
        "body-extractor-not-last",
        "A body extractor (`Json`, `Valid`, `Form`, `Multipart`) must be the handler's last argument, and only one.",
        "Move it last; add `#[laravel::routing::debug_handler]` for a readable error.",
        "laravel-rust-traps/routing.md, trap 3",
    ),
    trap(
        "route-name",
        "There are no named routes.",
        "Links from the handler: `route!(show, post)?`, `redirect!(show, post)`.",
        "laravel-rust-traps/routing.md, trap 4",
    ),
    trap(
        "middleware-next",
        "`Next::run` returns a `Response`, not a `Result`.",
        "`let response = next.run(request).await;`",
        "laravel-rust-traps/routing.md, trap 6",
    ),
    trap(
        "route-facade",
        "There is no `Route` facade.",
        "Route files: `pub fn routes(route: &mut Router) { route.get(\"/\", home); }`.",
        "laravel-rust-traps/routing.md",
    ),
    // requests
    trap(
        "validator-facade",
        "No `Validator` facade, `FormRequest` or `validate(&[..])`.",
        "`#[laravel::input] #[validate(anyone)] pub struct StorePost { #[validate(required, max_length(255))] title: String }`, taken as `Valid(form): Valid<StorePost>`.",
        "laravel-rust-traps/requests.md, trap 1",
    ),
    trap(
        "rule-string",
        "Validation rules are not `|`-separated strings.",
        "`#[validate(required, max_length(255))]` on the field of a `#[laravel::input]` struct.",
        "laravel-rust-traps/requests.md, trap 1",
    ),
    trap(
        "php-rule-names",
        "PHP rule names (`max`, `min`, `in`, `nullable`, `integer`, ..) do not exist.",
        "`max_length`/`min_length` (strings), `max_value`/`min_value` (numbers), `max_items`/`min_items` (arrays), `one_of(..)`, an `Option<T>` field for nullable, the field type for integer/boolean/array.",
        "laravel-rust-traps/requests.md, trap 2",
    ),
    trap(
        "valid-without-authorization",
        "A type used with `Valid<T>` needs an authorization rule.",
        "`#[validate(anyone)]`, `#[validate(authenticated)]` or `#[validate(authorize(..))]` on the struct.",
        "laravel-rust-traps/requests.md, trap 3",
    ),
    trap(
        "json-deserialize-only",
        "`Json<T>` as an argument needs an input type, not only `Deserialize`.",
        "`#[laravel::input]` on the struct.",
        "laravel-rust-traps/requests.md, trap 4",
    ),
    trap(
        "response-json",
        "`Response` has no `json` constructor.",
        "Return `Json(value)`, or `(StatusCode::CREATED, Json(value))` with a status.",
        "laravel-rust-traps/requests.md, trap 5",
    ),
    trap(
        "session-result",
        "`request.session()` returns a `Result`.",
        "`request.session()?.put(..)`, or take the `Session` extractor.",
        "laravel-rust-traps/requests.md, trap 6",
    ),
    // errors
    trap(
        "std-result",
        "`Result` with one parameter is not in the prelude: this is std's `Result<T, E>`.",
        "`-> laravel::Result<T>`",
        "laravel-rust-traps/errors.md, trap 1",
    ),
    trap(
        "abort-statement",
        "`abort(..)` returns an error; as a statement it is dropped and the handler goes on.",
        "`laravel::abort!(403)` or `return Err(laravel::abort(403));`",
        "laravel-rust-traps/errors.md, trap 2",
    ),
    trap(
        "string-error",
        "String errors do not convert into `laravel::Error`, and their text would be hidden from the client.",
        "`laravel::abort!(429, \"Quota reached\")`, or `invalid!` for a field error.",
        "laravel-rust-traps/errors.md, trap 4",
    ),
    trap(
        "tokio-spawn",
        "`tokio::spawn` loses the application context: framework calls inside panic.",
        "`laravel::task::spawn(..)`, `laravel::task::background(..)`, or a queued job for durable work.",
        "laravel-rust-traps/errors.md, trap 7",
    ),
    trap(
        "dd",
        "There is no `dd!`/`dump!`.",
        "`tracing::debug!(..)` or std `dbg!(..)`.",
        "laravel-rust-traps/SKILL.md",
    ),
    trap(
        "other-facade",
        "There are no facades (`Log::`, `Cache::`, `Storage::`, `Config::`, `Crypt::`, `DB::`).",
        "Free functions in modules (`laravel::cache`, `laravel::storage`), extractors (`Section<T>`, `Inject<T>`), `tracing::info!` for logs, `Model::query()` for the database.",
        "laravel-rust-traps/SKILL.md",
    ),
    // auth
    trap(
        "auth-facade",
        "No `Auth`, `Hash` or `Gate` facade.",
        "`auth: Auth<User>` extractor and `auth.attempt(..).await`; `laravel::hash::check(plain, hash).await`; a `#[policy]` and `authorize`.",
        "laravel-rust-traps/auth.md, traps 1, 6, 7",
    ),
    trap(
        "auth-by-hand",
        "Login by hand in the session reimplements the guard.",
        "`auth.attempt(..).await` / `auth.login(&user).await` with the `Auth<User>` extractor; `Authenticated<User>` or the `Authenticate` middleware to protect routes.",
        "laravel-rust-traps/auth.md, traps 1, 5",
    ),
    trap(
        "password-string",
        "Passwords are not `String`: `attempt` takes `&Password`, and a model stores a `PasswordHash`.",
        "Form field `password: laravel::hash::Password`; model field `#[serde(skip)] pub password: PasswordHash`.",
        "laravel-rust-traps/auth.md, traps 2, 3",
    ),
    trap(
        "password-hash-serde",
        "`PasswordHash` and `RememberToken` are not serialisable.",
        "`#[serde(skip)]` on the field.",
        "laravel-rust-traps/auth.md, trap 3",
    ),
    trap(
        "auth-not-awaited",
        "`attempt`, `login`, `logout` are lazy futures: without `.await` nothing happens.",
        "`auth.attempt(..).await?`",
        "laravel-rust-traps/auth.md, trap 4",
    ),
    trap(
        "hash-not-awaited",
        "`laravel::hash::check` and `make` are async.",
        "`laravel::hash::check(plain, hash).await` (plain password first).",
        "laravel-rust-traps/auth.md, trap 6",
    ),
    // queues
    trap(
        "impl-job",
        "`Job` is not implemented by hand: options are `#[job]` arguments and `handle` consumes `self`.",
        "`#[derive(Queueable)] pub struct SendWelcomeEmail { .. }` + `#[job(tries = 3)] impl SendWelcomeEmail { async fn handle(self) -> laravel::Result<()> { .. } }`",
        "laravel-rust-traps/queues.md, trap 1",
    ),
    trap(
        "dispatch-not-awaited",
        "`dispatch()` returns a lazy future: nothing is queued until `.await`.",
        "`SendWelcomeEmail { id }.dispatch().await?;`",
        "laravel-rust-traps/queues.md, trap 2",
    ),
    trap(
        "job-handle-args",
        "A job's `handle` takes `self` and only `Inject<T>`, `Section<T>` and one `&Attempt`.",
        "`async fn handle(self, mailer: Inject<Mailer>, attempt: &Attempt) -> laravel::Result<()>`",
        "laravel-rust-traps/queues.md, trap 3",
    ),
    // testing
    trap(
        "test-client",
        "There is no `TestClient`.",
        "`#[laravel::test] async fn status(app: Application) { app.get(\"/api/status\").await.assert_ok(); }`",
        "laravel-rust-traps/testing.md, trap 1",
    ),
    trap(
        "acting-as-app",
        "`acting_as` is on the request, not on the application.",
        "`app.get(\"/dashboard\").acting_as(&user).await.assert_ok();`",
        "laravel-rust-traps/testing.md, trap 2",
    ),
    trap(
        "fake-dropped",
        "A fake is a guard: `let _ =` (or no binding) drops it at once.",
        "`let queue = queue::fake();` kept until the assertions.",
        "laravel-rust-traps/testing.md, trap 3",
    ),
    trap(
        "db-assert-not-awaited",
        "Database assertions and `seed` are futures: without `.await` they check nothing.",
        "`app.assert_database_has(\"posts\", ..).await;`",
        "laravel-rust-traps/testing.md, trap 4",
    ),
    // views
    trap(
        "view-with",
        "No `View::make` and no `.with(key, value)`.",
        "`view(\"greeting\", data! { name => \"James\" })`",
        "laravel-rust-traps/views.md, trap 1",
    ),
    trap(
        "view-imports",
        "Only `view` and `data!` come from the prelude.",
        "Import `laravel::view::View`, `laravel::inertia::{self, Page, props}`, `laravel::head::{self, Head}`.",
        "laravel-rust-traps/views.md, trap 2",
    ),
    trap(
        "inertia-closure-move",
        "Inertia prop callbacks must own what they capture.",
        "`inertia::lazy(async move || team.len())` with cloned values.",
        "laravel-rust-traps/views.md, trap 4",
    ),
    // bootstrap
    trap(
        "laravel-rust-path",
        "The package is `laravel-rust` but the crate is `laravel`.",
        "`use laravel::prelude::*;`",
        "laravel-rust-traps/bootstrap.md, trap 1",
    ),
    trap(
        "async-trait",
        "`#[async_trait]` is not in the prelude and the framework does not use it; extension points are attributes.",
        "Native `async fn` in traits; for the framework, its attributes (`#[job]`, `#[singleton]`, `#[middleware]`, `migrate` functions).",
        "laravel-rust-traps/bootstrap.md, trap 2",
    ),
    trap(
        "sync-service-factory",
        "A service factory is async and returns `laravel::Result<T>`.",
        "`#[singleton] async fn stripe(config: Section<StripeConfig>) -> laravel::Result<Stripe> { .. }`",
        "laravel-rust-traps/bootstrap.md, trap 3",
    ),
    trap(
        "section-default",
        "`#[derive(Section)]` already derives `Default`.",
        "`#[derive(Clone, Section)]`",
        "laravel-rust-traps/bootstrap.md, trap 4",
    ),
    trap(
        "once-borrowed-args",
        "`#[laravel::once]` arguments are owned and `Hash` (they key the cache).",
        "`team: String` instead of `team: &str`.",
        "laravel-rust-traps/bootstrap.md, trap 5",
    ),
    // cli
    trap(
        "clap-direct",
        "clap comes through `laravel::console::clap`, not a direct dependency.",
        "`use laravel::console::clap::{self, Parser};`",
        "laravel-rust-traps/cli.md, trap 1",
    ),
    trap(
        "signature-string",
        "No Artisan signature strings.",
        "A `#[command(\"posts:publish\")]` function with clap-derived arguments.",
        "laravel-rust-traps/cli.md, trap 1",
    ),
    trap(
        "table-vec-rows",
        "`console.table` rows are arrays sized like the headers, not `Vec`s.",
        "`console.table([\"Name\", \"Email\"], [[name, email]])`",
        "laravel-rust-traps/cli.md, trap 3",
    ),
    trap(
        "process-unchecked",
        "`process::run` is `Ok` for a non-zero exit.",
        "`process::run([\"git\", \"pull\"]).await?.ensure_successful()?;`",
        "laravel-rust-traps/cli.md, trap 4",
    ),
    trap(
        "tokio-main",
        "`main` is synchronous: the application starts its own runtime.",
        "`fn main() -> ExitCode { app::configure().run() }`",
        "laravel-rust-traps/cli.md, trap 5",
    ),
];

/// Every trap id, for tests.
pub fn trap_ids() -> impl Iterator<Item = &'static str> {
    TRAPS.iter().map(|t| t.id)
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid trap regex")
}

/// Checks that are one regex over the code (string contents blanked) or over the text (strings kept).
static SIMPLE: LazyLock<Vec<(&'static str, Regex, bool)>> = LazyLock::new(|| {
    let code = |id, p: &str| (id, re(p), false);
    let text = |id, p: &str| (id, re(p), true);
    vec![
        code(
            "migration-trait",
            r"\bimpl\s+(?:[\w:]+::)?Migration\s+for\b|\bfn\s+(?:up|down)\s*\(\s*&\s*self\s*,\s*\w+\s*:\s*&\s*(?:mut\s+)?(?:[\w:]+::)?Schema\b",
        ),
        text("migrations-expression", r#"\bmigrations!\s*\(\s*""#),
        code(
            "any-database-types",
            r"\bAny(?:Transaction|Connection|Query|Row|QueryResult|ResultSet)\b|\b(?:default_)?connection_for\s*(?:::|\()",
        ),
        code(
            "modifier-after-constrained",
            r"\.(?:constrained|references)\s*\([^)]*\)\s*\.\s*(?:nullable|default|unique|index|comment|unsigned|use_current)\s*\(",
        ),
        code(
            "timestamps-modifier",
            r"\.timestamps\s*\(\s*\)\s*\.\s*(?:nullable|default|use_current)\s*\(",
        ),
        text(
            "framework-tables",
            r#"(?i:create\s+table\s+(?:if\s+not\s+exists\s+)?)[`"']?(?:jobs|failed_jobs|job_batches|sessions|cache|cache_locks)\b|\.create\s*\(\s*"(?:jobs|failed_jobs|job_batches|sessions|cache|cache_locks)""#,
        ),
        code("model-derive", r"#\[\s*derive\s*\([^)]*\bModel\b"),
        code("sqlx", r"\bsqlx::"),
        code("where-chain", r"(?:\.|::)(?:where|or_where)(?:_\w+)?\s*\("),
        code(
            "create-slice",
            r"::create\s*\(\s*&?\s*(?:\[|vec!|(?:serde_json::)?json!)",
        ),
        code(
            "relation-method",
            r"\.(?:has_many|has_one|belongs_to|belongs_to_many|has_many_through|morph_many|morph_to)\s*(?:::\s*<[^>]*>\s*)?\(",
        ),
        code(
            "column-attr",
            r"#\[\s*column\s*=|#\[\s*(?:laravel::model::)?model\s*\(\s*table\s*\(",
        ),
        code(
            "path-extractor",
            r"\bPath\s*\(\s*(?:mut\s+)?\w+\s*\)\s*:\s*(?:[\w:]+::)?Path\s*<",
        ),
        text("api-prefix", r#"\broute\s*\.\s*\w+\s*\(\s*"/api(?:/|")"#),
        code("route-name", r"\broute\s*\.[^;]*?\)\s*\.\s*name\s*\("),
        text("route-name", r#"(?:^|[^\w.:!])route\s*\(\s*""#),
        code(
            "middleware-next",
            r"\bnext\s*\.\s*run\s*\([^)]*\)\s*\.\s*await\s*\?",
        ),
        code(
            "validator-facade",
            r"\bFormRequest\b|\.validate\s*\(\s*&?\s*(?:\[|vec!)",
        ),
        code("response-json", r"\bResponse::json\s*\("),
        code("session-result", r"\.session\s*\(\s*\)\s*\."),
        code(
            "abort-statement",
            r"(?m)^\s*(?:laravel::)?abort\s*\([^;{}]*\)\s*;",
        ),
        text("string-error", r#"\bErr\s*\(\s*(?:"|format!|String::from)"#),
        code("tokio-spawn", r"\btokio::(?:task::)?spawn\s*\("),
        code("dd", r"\b(?:dd|dump)!\s*\("),
        text(
            "auth-by-hand",
            r#"\.put\s*\(\s*"(?:user_id|auth_id|logged_in|auth)""#,
        ),
        code("impl-job", r"\bimpl\s+(?:[\w:]+::)?Job\s+for\b"),
        code("test-client", r"\bTestClient\b"),
        code("acting-as-app", r"\bapp\s*\.\s*acting_as\s*\("),
        code(
            "fake-dropped",
            r"\blet\s+_\s*(?::[^=]*)?=\s*(?:[\w:]+::)?fake\s*\(|(?m)^\s*(?:\w+::)+fake\s*\(\s*\)\s*;",
        ),
        code(
            "view-with",
            r"\bview\s*\([^;]*?\)\s*\.\s*with\s*\(|\bView::make\s*\(",
        ),
        code("laravel-rust-path", r"\blaravel_rust::"),
        code("async-trait", r"#\[\s*(?:async_trait::)?async_trait\b"),
        code(
            "section-default",
            r"#\[\s*derive\s*\([^)]*(?:\bDefault\b[^)]*\bSection\b|\bSection\b[^)]*\bDefault\b)",
        ),
        code("clap-direct", r"(?m)^\s*use\s+clap\b"),
        text("signature-string", r#"\bsignature\s*[:=]\s*""#),
        code("tokio-main", r"#\[\s*tokio::main\b"),
    ]
});

/// Lazy calls: the rest of the statement must contain `.await` (or, for `process::run`,
/// `ensure_successful`).
static LAZY: LazyLock<Vec<(&'static str, Regex, &'static str)>> = LazyLock::new(|| {
    vec![
        (
            "dispatch-not-awaited",
            re(r"\.dispatch\s*\(|\bqueue::dispatch\s*\("),
            ".await",
        ),
        (
            "hash-not-awaited",
            re(r"\bhash::(?:check|make)\s*\("),
            ".await",
        ),
        (
            "auth-not-awaited",
            re(r"\.(?:attempt|login|logout|login_using_id)\s*\("),
            ".await",
        ),
        (
            "schema-not-awaited",
            re(r"\.schema\s*\(\s*\)\s*\.\s*(?:create|alter|table|drop|drop_if_exists|rename)\s*\("),
            ".await",
        ),
        (
            "db-assert-not-awaited",
            re(r"\.(?:assert_database_\w+|seed)\s*\("),
            ".await",
        ),
        (
            "process-unchecked",
            re(r"\bprocess::run\s*\("),
            "ensure_successful",
        ),
    ]
});

const FACADES: &[(&str, &str)] = &[
    ("Auth", "auth-facade"),
    ("Hash", "auth-facade"),
    ("Gate", "auth-facade"),
    ("Schema", "schema-facade"),
    ("Validator", "validator-facade"),
    ("Route", "route-facade"),
    ("DB", "other-facade"),
    ("Log", "other-facade"),
    ("Cache", "other-facade"),
    ("Storage", "other-facade"),
    ("Config", "other-facade"),
    ("Crypt", "other-facade"),
];

const GENERATED_METHODS: &[&str] = &[
    "update", "delete", "find", "create", "query", "load", "fill", "refresh", "is",
];

/// Check a snippet. Returns warnings in source order, one per trap and line.
pub fn check(snippet: &str) -> TrapReport {
    let src = Source::new(snippet);
    let mut hits = Vec::new();
    simple(&src, &mut hits);
    lazy(&src, &mut hits);
    facades(&src, &mut hits);
    rule_strings(&src, &mut hits);
    php_rules(&src, &mut hits);
    std_result(&src, &mut hits);
    structs_and_fns(&src, &mut hits);
    closures(&src, &mut hits);
    view_imports(&src, &mut hits);
    clap_paths(&src, &mut hits);
    table_rows(&src, &mut hits);

    let by_id: HashMap<&str, &Trap> = TRAPS.iter().map(|t| (t.id, t)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut lines: Vec<(usize, &'static str)> = hits
        .into_iter()
        .map(|(id, at)| (src.line_of(at), id))
        .filter(|key| seen.insert(*key))
        .collect();
    lines.sort();
    let warnings = lines
        .into_iter()
        .map(|(line, id)| {
            let t = by_id[id];
            Warning {
                rule: id.to_string(),
                line,
                code: snippet
                    .lines()
                    .nth(line - 1)
                    .unwrap_or("")
                    .trim()
                    .to_string(),
                problem: t.problem.to_string(),
                fix: t.fix.to_string(),
                read: t.read.to_string(),
            }
        })
        .collect();
    TrapReport {
        warnings,
        checked: TRAPS.len(),
        limits: LIMITS,
    }
}

type Hits = Vec<(&'static str, usize)>;

/// The snippet with comments blanked (`text`) and also string contents blanked (`code`), both
/// byte-aligned with the original.
struct Source {
    text: String,
    code: String,
    line_starts: Vec<usize>,
}

impl Source {
    fn new(snippet: &str) -> Self {
        let (text, code) = mask(snippet);
        let line_starts = std::iter::once(0)
            .chain(snippet.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        Source {
            text,
            code,
            line_starts,
        }
    }

    fn line_of(&self, at: usize) -> usize {
        self.line_starts.partition_point(|&s| s <= at)
    }

    fn has(&self, pattern: &str) -> bool {
        re(pattern).is_match(&self.code)
    }
}

fn mask(src: &str) -> (String, String) {
    let b = src.as_bytes();
    let mut text = b.to_vec();
    let mut code = b.to_vec();
    let blank = |v: &mut Vec<u8>, from: usize, to: usize| {
        for c in &mut v[from..to] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    let mut i = 0;
    while i < b.len() {
        let next = b.get(i + 1).copied();
        match b[i] {
            b'/' if next == Some(b'/') => {
                let end = src[i..].find('\n').map_or(b.len(), |n| i + n);
                blank(&mut text, i, end);
                blank(&mut code, i, end);
                i = end;
            }
            b'/' if next == Some(b'*') => {
                let end = src[i + 2..].find("*/").map_or(b.len(), |n| i + 2 + n + 2);
                blank(&mut text, i, end);
                blank(&mut code, i, end);
                i = end;
            }
            b'r' if (next == Some(b'"') || next == Some(b'#'))
                && (i == 0 || !is_ident(b[i - 1])) =>
            {
                let hashes = b[i + 1..].iter().take_while(|&&c| c == b'#').count();
                if b.get(i + 1 + hashes) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let open = i + 1 + hashes + 1;
                let close = format!("\"{}", "#".repeat(hashes));
                let end = src[open..].find(&close).map_or(b.len(), |n| open + n);
                blank(&mut code, open, end);
                i = (end + close.len()).min(b.len());
            }
            b'"' => {
                let mut j = i + 1;
                while j < b.len() && b[j] != b'"' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                let end = j.min(b.len());
                blank(&mut code, i + 1, end);
                i = end + 1;
            }
            b'\'' => {
                // A char literal ('x', '\n', 'é'), else a lifetime.
                let rest = &src[i + 1..];
                let len = if let Some(escaped) = rest.strip_prefix('\\') {
                    escaped.find('\'').map(|n| n + 2)
                } else {
                    rest.chars()
                        .next()
                        .map(char::len_utf8)
                        .filter(|&n| rest.as_bytes().get(n) == Some(&b'\''))
                        .map(|n| n + 1)
                };
                match len {
                    Some(n) => {
                        blank(&mut code, i + 1, i + n);
                        i += n + 1;
                    }
                    None => i += 1,
                }
            }
            _ => i += 1,
        }
    }
    let s = |v: Vec<u8>| String::from_utf8(v).expect("only ASCII bytes are replaced, whole chars");
    (s(text), s(code))
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn simple(src: &Source, hits: &mut Hits) {
    for (id, regex, on_text) in SIMPLE.iter() {
        let hay = if *on_text { &src.text } else { &src.code };
        for m in regex.find_iter(hay) {
            hits.push((*id, m.start()));
        }
    }
}

fn lazy(src: &Source, hits: &mut Hits) {
    for (id, regex, needed) in LAZY.iter() {
        for m in regex.find_iter(&src.code) {
            if !statement_from(&src.code, m.start()).contains(needed) {
                hits.push((*id, m.start()));
            }
        }
    }
}

fn facades(src: &Source, hits: &mut Hits) {
    static FACADE: LazyLock<Regex> =
        LazyLock::new(|| re(r"\b([A-Z][A-Za-z]*)::([a-z_]\w*)\s*[(<]"));
    for c in FACADE.captures_iter(&src.code) {
        let whole = c.get(0).unwrap();
        if src.code[..whole.start()].ends_with("::") {
            continue;
        }
        if let Some((_, id)) = FACADES.iter().find(|(name, _)| *name == &c[1]) {
            hits.push((*id, whole.start()));
        }
    }
}

/// `"required|max:255"`-style rule strings.
fn rule_strings(src: &Source, hits: &mut Hits) {
    static STRING: LazyLock<Regex> = LazyLock::new(|| re(r#""(?:[^"\\]|\\.)*""#));
    static RULE: LazyLock<Regex> = LazyLock::new(|| {
        re(
            r"(?:^|\|)(?:required|nullable|sometimes|email|string|integer|max:|min:|unique:|exists:|in:)",
        )
    });
    for m in STRING.find_iter(&src.text) {
        let s = m.as_str();
        if s.contains('|') && RULE.is_match(&s[1..s.len() - 1]) {
            hits.push(("rule-string", m.start()));
        }
    }
}

fn php_rules(src: &Source, hits: &mut Hits) {
    static VALIDATE: LazyLock<Regex> = LazyLock::new(|| re(r"#\[\s*validate\s*\("));
    static PHP: LazyLock<Regex> = LazyLock::new(|| {
        re(
            r"\b(?:max|min|in|nullable|sometimes|integer|numeric|boolean|array|string|size|between|digits)\b",
        )
    });
    for m in VALIDATE.find_iter(&src.code) {
        let open = m.end() - 1;
        let Some(close) = matching(&src.code, open) else {
            continue;
        };
        if let Some(word) = PHP.find(&src.code[open..close]) {
            hits.push(("php-rule-names", open + word.start()));
        }
    }
}

fn std_result(src: &Source, hits: &mut Hits) {
    if src.has(r"\buse\s[^;]*\bResult\b[^;]*;|\btype\s+Result\b") {
        return;
    }
    static RESULT: LazyLock<Regex> = LazyLock::new(|| re(r"\bResult\s*<"));
    for m in RESULT.find_iter(&src.code) {
        if src.code[..m.start()].ends_with("::") {
            continue;
        }
        let open = m.end() - 1;
        if let Some(close) = matching(&src.code, open)
            && split_top(&src.code[open + 1..close]).len() == 1
        {
            hits.push(("std-result", m.start()));
        }
    }
}

fn closures(src: &Source, hits: &mut Hits) {
    static INERTIA: LazyLock<Regex> = LazyLock::new(|| {
        re(r"\binertia::(?:lazy|try_lazy|defer|optional|always|merge|deep_merge|once)\s*\(")
    });
    static FACTORY: LazyLock<Regex> = LazyLock::new(|| re(r"\.(?:singleton|bind|scoped)\s*\("));
    for m in INERTIA.find_iter(&src.code) {
        let arg = src.code[m.end()..].trim_start();
        let closure = arg.starts_with('|') || after_word(arg, "async").starts_with('|');
        if closure {
            hits.push(("inertia-closure-move", m.start()));
        }
    }
    for m in FACTORY.find_iter(&src.code) {
        let arg = after_word(src.code[m.end()..].trim_start(), "move");
        if !arg.starts_with('|') {
            continue;
        }
        let body = arg[1..].find('|').map_or("", |n| arg[n + 2..].trim_start());
        if !body.starts_with("async") {
            hits.push(("sync-service-factory", m.start()));
        }
    }
}

/// `s` without a leading keyword and the spaces after it.
fn after_word<'a>(s: &'a str, word: &str) -> &'a str {
    match s.strip_prefix(word) {
        Some(rest) if rest.starts_with(char::is_whitespace) => rest.trim_start(),
        _ => s,
    }
}

/// `-> View`, `Page`, `props!` or `Head::` in a file (it has `use` lines) that does not import them.
fn view_imports(src: &Source, hits: &mut Hits) {
    if !src.has(r"(?m)^\s*(?:pub\s+)?use\s") {
        return;
    }
    let checks = [
        (r"(?:->\s*|<\s*)View\b", "View", "view"),
        (r"(?:->\s*|<\s*)Page\b", "Page", "inertia"),
        (r"\bprops!", "props", "inertia"),
        (r"\bHead::", "Head", "head"),
    ];
    for (usage, name, module) in checks {
        let imported =
            format!(r"\buse\s[^;]*\b{name}\b[^;]*;|\buse\s+laravel::{module}::\*|::{name}\b");
        if let Some(m) = re(usage).find(&src.code)
            && !src.has(&imported)
        {
            hits.push(("view-imports", m.start()));
        }
    }
}

fn clap_paths(src: &Source, hits: &mut Hits) {
    if src.has(r"\bconsole::(?:clap\b|\{[^}]*\bclap\b)") || src.has(r"(?m)^\s*use\s+clap\b") {
        return;
    }
    static CLAP: LazyLock<Regex> = LazyLock::new(|| re(r"\bclap::"));
    if let Some(m) = CLAP
        .find_iter(&src.code)
        .find(|m| !src.code[..m.start()].ends_with("::"))
    {
        hits.push(("clap-direct", m.start()));
    }
}

fn table_rows(src: &Source, hits: &mut Hits) {
    static TABLE: LazyLock<Regex> = LazyLock::new(|| re(r"\.table\s*\("));
    static VEC_ROWS: LazyLock<Regex> = LazyLock::new(|| re(r"vec!\s*\[\s*vec!"));
    if TABLE.is_match(&src.code)
        && let Some(m) = VEC_ROWS.find(&src.code)
    {
        hits.push(("table-vec-rows", m.start()));
    }
}

struct Item<'a> {
    attrs: Vec<&'a str>,
    name: &'a str,
}

struct Field<'a> {
    attrs: Vec<&'a str>,
    name: &'a str,
    ty: &'a str,
    at: usize,
}

struct Arg<'a> {
    pattern: &'a str,
    ty: &'a str,
    at: usize,
}

fn structs_and_fns(src: &Source, hits: &mut Hits) {
    static STRUCT: LazyLock<Regex> =
        LazyLock::new(|| re(r"(?:\bpub(?:\s*\([^)]*\))?\s+)?\bstruct\s+(\w+)"));
    static FN: LazyLock<Regex> = LazyLock::new(|| {
        re(r"(?:\bpub(?:\s*\([^)]*\))?\s+)?(?:\bconst\s+)?(?:\basync\s+)?\bfn\s+(\w+)")
    });
    let code = &src.code;

    let mut structs: HashMap<&str, (Item, Vec<Field>)> = HashMap::new();
    for c in STRUCT.captures_iter(code) {
        let whole = c.get(0).unwrap();
        let item = Item {
            attrs: attrs_before(code, whole.start()),
            name: c.get(1).unwrap().as_str(),
        };
        let fields = fields_after(code, whole.end());
        structs.insert(item.name, (item, fields));
    }

    let model_attr = re(r"^#\[\s*(?:laravel::)?(?:model::)?model\b");
    let input_attr = re(r"^#\[\s*(?:laravel::)?(?:validation::)?input\b");
    let auth_rule = re(r"^#\[\s*validate\s*\([^\]]*\b(?:anyone|authenticated|authorize)\b");
    let derive_std = re(r"^#\[\s*derive\s*\([^)]*\b(?:Clone|Debug|Serialize)\b");
    let derive_validate = re(r"^#\[\s*derive\s*\([^)]*\bValidate\b");
    let is_model = |item: &Item| item.attrs.iter().any(|a| model_attr.is_match(a));

    for (item, fields) in structs.values() {
        if !is_model(item) {
            continue;
        }
        for attr in &item.attrs {
            if derive_std.is_match(attr) {
                hits.push(("model-std-derives", offset_in(code, attr)));
            }
        }
        for f in fields {
            if GENERATED_METHODS.contains(&f.name) {
                hits.push(("field-named-method", f.at));
            }
            let secret = f.ty.contains("PasswordHash") || f.ty.contains("RememberToken");
            if secret
                && !f
                    .attrs
                    .iter()
                    .any(|a| a.contains("serde") && a.contains("skip"))
            {
                hits.push(("password-hash-serde", f.at));
            }
        }
    }

    for c in re(r"\bimpl\s+(?:[\w:]+::)?Hooks\s+for\s+(\w+)").captures_iter(code) {
        if let Some((item, _)) = structs.get(&c[1])
            && let Some(attr) = item.attrs.iter().find(|a| model_attr.is_match(a))
            && !attr.contains("hooks")
        {
            hits.push(("hooks-without-flag", c.get(0).unwrap().start()));
        }
    }

    for c in re(r"\bValid\s*<\s*(\w+)\s*>").captures_iter(code) {
        if let Some((item, _)) = structs.get(&c[1])
            && !item.attrs.iter().any(|a| auth_rule.is_match(a))
        {
            hits.push(("valid-without-authorization", c.get(0).unwrap().start()));
        }
    }

    for c in re(r"\bJson\s*\(\s*\w+\s*\)\s*:\s*Json\s*<\s*(\w+)\s*>").captures_iter(code) {
        if let Some((item, _)) = structs.get(&c[1])
            && !item
                .attrs
                .iter()
                .any(|a| input_attr.is_match(a) || derive_validate.is_match(a))
        {
            hits.push(("json-deserialize-only", c.get(0).unwrap().start()));
        }
    }

    let has_job =
        src.has(r"#\[\s*(?:laravel::)?(?:queue::)?job\b|\bimpl\s+(?:[\w:]+::)?Job\s+for\b");
    let body = re(r"^(?:[\w:]+::)?(?:Json|Valid|Form|Multipart)\s*<");
    let job_arg = re(r"^(?:&\s*(?:[\w:]+::)?Attempt\b|(?:[\w:]+::)?(?:Inject|Section)\s*<)");
    let once_attr = re(r"^#\[\s*(?:laravel::)?once\b");
    for c in FN.captures_iter(code) {
        let whole = c.get(0).unwrap();
        let name = c.get(1).unwrap().as_str();
        let Some(args) = fn_args(code, whole.end()) else {
            continue;
        };
        if whole.as_str().contains("async") {
            let bodies: Vec<&Arg> = args.iter().filter(|a| body.is_match(a.ty)).collect();
            if let Some(first) = bodies.first()
                && (bodies.len() > 1 || args.last().is_some_and(|l| l.at != first.at))
            {
                hits.push(("body-extractor-not-last", first.at));
            }
        }
        if has_job && name == "handle" {
            for (i, a) in args.iter().enumerate() {
                let by_value_self = i == 0 && matches!(a.pattern, "self" | "mut self");
                if !by_value_self && !job_arg.is_match(a.ty) {
                    hits.push(("job-handle-args", a.at));
                }
            }
        }
        if attrs_before(code, whole.start())
            .iter()
            .any(|a| once_attr.is_match(a))
        {
            for a in args.iter().filter(|a| a.ty.starts_with('&')) {
                hits.push(("once-borrowed-args", a.at));
            }
        }
    }

    update_without_mut(code, hits);
    password_strings(code, hits);
}

fn password_strings(code: &str, hits: &mut Hits) {
    static PASSWORD: LazyLock<Regex> =
        LazyLock::new(|| re(r"\bpassword\w*\s*:\s*(?:std::string::)?String\b"));
    for m in PASSWORD.find_iter(code) {
        hits.push(("password-string", m.start()));
    }
}

/// `update!(post { .. })` where the last binding of `post` before it is not `mut`.
fn update_without_mut(code: &str, hits: &mut Hits) {
    static UPDATE: LazyLock<Regex> = LazyLock::new(|| re(r"\bupdate!\s*\(\s*(\w+)\s*\{"));
    for c in UPDATE.captures_iter(code) {
        let var = &c[1];
        let at = c.get(0).unwrap().start();
        let binding = re(&format!(
            r"\blet\s+(mut\s+)?{var}\b|[(,]\s*(mut\s+)?{var}\s*:\s*(&\s*mut\b)?"
        ));
        if let Some(last) = binding.captures_iter(&code[..at]).last()
            && last.get(1).is_none()
            && last.get(2).is_none()
            && last.get(3).is_none()
        {
            hits.push(("update-not-mut", at));
        }
    }
}

/// Attributes right before an item (skipping visibility), as slices of `code`.
fn attrs_before(code: &str, item_start: usize) -> Vec<&str> {
    let mut attrs = Vec::new();
    let mut end = code[..item_start].trim_end().len();
    while code[..end].ends_with(']') {
        let Some(open) = matching_back(code, end - 1) else {
            break;
        };
        if !code[..open].ends_with('#') {
            break;
        }
        attrs.push(&code[open - 1..end]);
        end = code[..open - 1].trim_end().len();
    }
    attrs.reverse();
    attrs
}

fn offset_in(code: &str, slice: &str) -> usize {
    slice.as_ptr() as usize - code.as_ptr() as usize
}

/// Named fields of the struct whose name ends at `from`.
fn fields_after(code: &str, from: usize) -> Vec<Field<'_>> {
    let rest = &code[from..];
    let Some(brace) = rest.find(['{', ';', '(']) else {
        return Vec::new();
    };
    if !rest[brace..].starts_with('{') {
        return Vec::new();
    }
    let open = from + brace;
    let Some(close) = matching(code, open) else {
        return Vec::new();
    };
    let mut fields = Vec::new();
    for (offset, part) in split_top(&code[open + 1..close]) {
        let mut at = open + 1 + offset;
        let mut s = part;
        let mut attrs = Vec::new();
        loop {
            let trimmed = s.trim_start();
            at += s.len() - trimmed.len();
            s = trimmed;
            if !s.starts_with("#[") {
                break;
            }
            let Some(end) = matching(code, at + 1) else {
                break;
            };
            attrs.push(&code[at..=end]);
            s = &s[end + 1 - at..];
            at = end + 1;
        }
        let decl = s.trim_start_matches("pub").trim_start();
        let decl = if decl.starts_with('(') {
            decl.find(')').map_or(decl, |n| decl[n + 1..].trim_start())
        } else {
            decl
        };
        if let Some((name, ty)) = decl.split_once(':') {
            let name = name.trim();
            if !name.is_empty() && name.bytes().all(is_ident) {
                fields.push(Field {
                    attrs,
                    name,
                    ty: ty.trim(),
                    at,
                });
            }
        }
    }
    fields
}

/// Arguments of the fn whose name ends at `from`.
fn fn_args(code: &str, from: usize) -> Option<Vec<Arg<'_>>> {
    let mut open = from + code[from..].len() - code[from..].trim_start().len();
    if code[open..].starts_with('<') {
        open = matching(code, open)? + 1;
        open += code[open..].len() - code[open..].trim_start().len();
    }
    if !code[open..].starts_with('(') {
        return None;
    }
    let close = matching(code, open)?;
    let args = split_top(&code[open + 1..close])
        .into_iter()
        .map(|(offset, part)| {
            let lead = part.len() - part.trim_start().len();
            let part = part.trim();
            let (pattern, ty) = part.split_once(':').unwrap_or((part, ""));
            Arg {
                pattern: pattern.trim(),
                ty: ty.trim(),
                at: open + 1 + offset + lead,
            }
        })
        .filter(|a| !a.pattern.is_empty())
        .collect();
    Some(args)
}

fn bracket_pair(c: u8) -> Option<(u8, bool)> {
    match c {
        b'(' => Some((b')', true)),
        b'[' => Some((b']', true)),
        b'{' => Some((b'}', true)),
        b'<' => Some((b'>', true)),
        b')' => Some((b'(', false)),
        b']' => Some((b'[', false)),
        b'}' => Some((b'{', false)),
        b'>' => Some((b'<', false)),
        _ => None,
    }
}

/// `<`/`>` that are not brackets: `->`, `=>`, comparisons with spaces around.
fn is_arrow(b: &[u8], i: usize) -> bool {
    match b[i] {
        b'>' => i > 0 && matches!(b[i - 1], b'-' | b'='),
        b'<' => b.get(i + 1) == Some(&b'='),
        _ => false,
    }
}

/// Index of the bracket closing the one at `open`.
fn matching(code: &str, open: usize) -> Option<usize> {
    let b = code.as_bytes();
    let (close, true) = bracket_pair(b[open])? else {
        return None;
    };
    let angle = b[open] == b'<';
    let mut depth = 0usize;
    for (i, &c) in b.iter().enumerate().skip(open) {
        if !angle && (c == b'<' || c == b'>') || is_arrow(b, i) {
            continue;
        }
        if c == b[open] {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Index of the bracket opening the one at `close` (no angle brackets).
fn matching_back(code: &str, close: usize) -> Option<usize> {
    let b = code.as_bytes();
    let (open, false) = bracket_pair(b[close])? else {
        return None;
    };
    let mut depth = 0usize;
    for i in (0..=close).rev() {
        if b[i] == b[close] {
            depth += 1;
        } else if b[i] == open {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Split at commas outside brackets; each part with its offset in `s`.
fn split_top(s: &str) -> Vec<(usize, &str)> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    let mut parts = Vec::new();
    let mut start = 0;
    for i in 0..b.len() {
        if is_arrow(b, i) {
            continue;
        }
        match b[i] {
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b')' | b']' | b'}' | b'>' => depth -= 1,
            b',' if depth == 0 => {
                parts.push((start, &s[start..i]));
                start = i + 1;
            }
            _ => {}
        }
    }
    if !s[start..].trim().is_empty() {
        parts.push((start, &s[start..]));
    }
    parts
}

/// From `start` to the end of its statement: a `;` or a block-opening `{` at depth 0, or the
/// bracket that closes the enclosing expression.
fn statement_from(code: &str, start: usize) -> &str {
    let b = code.as_bytes();
    let mut depth = 0i32;
    for i in start..b.len() {
        match b[i] {
            b'(' | b'[' => depth += 1,
            b'{' if depth == 0 => return &code[start..i],
            b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth < 0 {
                    return &code[start..i];
                }
            }
            b';' if depth == 0 => return &code[start..i],
            _ => {}
        }
    }
    &code[start..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masking_keeps_offsets() {
        let src = "let s = \"Auth::check(x)\"; // Hash::check(y)\nlet c = '\"'; let l: &'a str;";
        let (text, code) = mask(src);
        assert_eq!(text.len(), src.len());
        assert!(text.contains("Auth::check"));
        assert!(!text.contains("Hash::check"));
        assert!(!code.contains("Auth::check"));
        assert!(code.contains("&'a str"));
    }

    #[test]
    fn statement_ends_at_block_or_semicolon() {
        let code = "if hash::check(a, b) { x }";
        assert_eq!(statement_from(code, 3), "hash::check(a, b) ");
        let code = "tx.schema().create(\"p\", |t| { t.id(); }).await";
        assert!(statement_from(code, 2).ends_with(".await"));
    }
}
