# Agent traps (laravel-rust 0.1.4)

Inputs: the "Traps" sections of the eleven notes in `research/domains/`, and the five no-kit baseline runs in
`research/baseline/` (results and method in `research/baseline/RESULTS.md`). Source citations are relative to
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`, docs citations to `laravel-rust-0.1.4/`.

Ranking: score = F × S.
- F (frequency): number of the five baseline tasks whose code made the mistake. `est.` = not seen in the baseline
  (masked or not reached), counted as 1 because it sits on the path of one of the five tasks.
- S (severity): 3 = compiles but is wrong at run time (silent no-op, panic, wrong URL, missing table); 2 = compile
  error the compiler message does not fix (the agent needs the real API); 1 = compile error the message fixes.
- Ties: observed before estimated.

Baseline caveat: rustc stops at name resolution, so the baseline shows mostly invented names; type-level traps behind
them (lazy futures, extractor order, `Password`) are masked and appear here as `est.`.

## Top 20

| # | F×S | Domain | What an agent writes | Why it fails | Correct code (verified) | Source |
|---|---|---|---|---|---|---|
| 1 | 4×3=12 | migrations | `impl Migration for X { async fn up(&self, schema: &Schema) .. async fn down .. }` with `#[async_trait]` (tasks 1-3), or `migrations/*.sql` (task 4); files in `migrations/` or `src/database/` | No `Migration` trait, no `up`/`down` (compile error if defined), no Schema facade. Files outside the registered dir are never compiled or run: no error at all (tasks 3, 4) | File `database/migrations/<ts>_<name>.rs` with `pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> { tx.schema().create("posts", \|table\| { table.id(); .. }).await }`, registered with `.with_migrations(laravel::db::migrations!("database/migrations"))` | laravel-rust-database-macros-0.1.4/src/migrations.rs:106 laravel-rust-database-macros-0.1.4/src/migrations.rs:114 laravel-rust-0.1.4/src/foundation/mod.rs:749 docs/schema.md:34 |
| 2 | 4×2=8 | orm | `#[derive(Debug, Clone, Serialize, sqlx::FromRow, Model)] #[model(table = "posts")]` | No `Model` derive; the attribute macro is `#[laravel::model::model]`, which adds `Clone`, `Debug`, `Serialize` itself (deriving them again is an error) | `#[laravel::model::model] pub struct Post { pub id: i64, pub title: String, .. }`; table defaults to the pluralised snake name, `table = ".."` only to override | laravel-rust-model-macros-0.1.4/src/model.rs:1419 laravel-rust-model-macros-0.1.4/src/model.rs:55 docs/models.md:91 |
| 3 | 4×2=8 | requests | `Validator::make(&body, &[("title", "required\|max:255")])` (1), `request.validate(&[(field, "rules")])` (2), `#[derive(Validate)] #[validate(max = 255)]` + `FormRequest<T>` (4), validation by hand with a guessed 422 body (5) | No validator facade, no rule strings, no `FormRequest`; PHP rule names (`max`, `min`, `nullable`, ..) do not exist. Hand-written validation compiles but bypasses the framework's 422/redirect rendering | `#[laravel::input(fills = Post)] #[validate(anyone)] pub struct StorePost { #[validate(required, max_length(255))] title: String, .. }` taken as `Valid(form): Valid<StorePost>` | laravel-rust-validation-macros-0.1.4/src/validation/entries.rs:98 laravel-rust-validation-macros-0.1.4/src/validation/entries.rs:356 laravel-rust-http-0.1.4/src/validation/mod.rs:3076 docs/validation.md:67 |
| 4 | 4×2=8 | orm | `Post::create(&[("title", v)])`, `User::query().where_eq("email", e).first()`, `self.has_many::<Book>("author_id")`, `Post::find(id)` handled as a 404 by hand | No where-chains, no column-name strings, no relation methods. Columns are typed fields, writes are macros, relations are fields | `create!(Post { title, body }).await?`; `User::query().filter(User::email.eq(e)).first().await?`; relation field `#[belongs_to] pub author: BelongsTo<Author>` / `#[has_many] pub books: HasMany<Book>` | laravel-rust-0.1.4/src/model/mod.rs:168 laravel-rust-database-0.1.4/src/db/builder.rs:306 docs/models.md:480 docs/models.md:888 |
| 5 | 3×2=6 | errors | `use laravel::prelude::*;` then `-> Result<Json<Post>>` | `Result` is std's (two type parameters): `laravel::Result`/`laravel::Error` are not in the prelude | `-> laravel::Result<Json<Post>>` | laravel-rust-0.1.4/src/prelude.rs:18 laravel-rust-0.1.4/src/prelude.rs:47 |
| 6 | 2×2=4 | routing | `async fn show(Path(id): Path<i64>)` (axum) then `Post::find(id)` + manual 404 | No `Path` in the framework or prelude. Route params are `Params<T>`; better, route model binding resolves the model and returns 404 itself | `route.get("/posts/{post}", show);` + `async fn show(post: Post)`; or `Params(id): Params<i64>` | laravel-rust-0.1.4/src/model/route.rs:1 docs/models.md:761 laravel-rust-http-0.1.4/src/routing/params.rs:42 |
| 7 | 2×2=4 | requests | `Response::json(json!({..})).status(422)` | `Response` has no `json` constructor | `Json(value)` (prelude) or a `(StatusCode, Json(value))` tuple; `.into_response()` on each branch when they differ | laravel-rust-0.1.4/src/prelude.rs:36 laravel-rust-http-0.1.4/src/http/into_response.rs:255 docs/responses.md:234 |
| 8 | 1×3=3 | routing | Inside the `.api(api)` routes file: `route.get("/api/status", ..)` | `.api(..)` already prefixes `/api`: the route is served at `/api/api/status`; compiles, 404 at run time | `route.get("/status", ..)` in the api file | laravel-rust-http-0.1.4/src/routing/files.rs:33 laravel-rust-http-0.1.4/src/routing/files.rs:85 |
| 9 | 1×3=3 | queues | Hand-written `jobs` / `failed_jobs` tables in SQL (task 4) | The database queue uses the framework's own schema; Laravel PHP's layout is not it | Migration file containing only `laravel::queue::tables!();` | laravel-rust-database-macros-0.1.4/src/lib.rs:63 laravel-rust-0.1.4/src/queue.rs:117 |
| 10 | est.×3=3 | queues | `SendWelcomeEmail { id }.dispatch();` (also `auth.login(..)`, `auth.attempt(..)`, prompts) | Returns `PendingDispatch`, a `#[must_use]` `IntoFuture`: nothing is pushed until `.await` (only a warning) | `SendWelcomeEmail { id }.dispatch().await?;` | laravel-rust-queue-0.1.4/src/queue/dispatch.rs:50 laravel-rust-http-0.1.4/src/auth/guard.rs:788 |
| 11 | est.×3=3 | orm | `Book::find(id)` then reads `book.author` | Relations are never lazy: reading one not loaded with `with`/`load` panics | `with(Book::author)` on the query, or `load` on a model already held, before reading | laravel-rust-database-0.1.4/src/model/loaded.rs:438 docs/model-relationships.md:757 docs/model-relationships.md:851 |
| 12 | est.×3=3 | migrations | A new file dropped into `database/migrations/` | `migrations!` is expanded at compile time; adding/removing a file does not trigger a rebuild, so the migration is silently missing | `build.rs`: `println!("cargo::rerun-if-changed=database/migrations");` | laravel-rust-0.1.4/src/db/mod.rs:100 docs/migrations.md:263 |
| 13 | est.×3=3 | errors | `laravel::abort(403);` as a statement (PHP `abort(403)`) | `abort` returns an `Error`; as a statement it is dropped and the handler goes on | `laravel::abort!(403)` or `return Err(laravel::abort(403))` | laravel-rust-core-0.1.4/src/error.rs:694 |
| 14 | est.×3=3 | testing | `let _ = queue::fake();` then asserts on dispatched jobs | The fake is a guard: `let _` drops it at once; tests then run jobs inline on `sync` | `let queue = queue::fake();` | laravel-rust-queue-0.1.4/src/queue/fake.rs:83 laravel-rust-0.1.4/src/foundation/mod.rs:418 |
| 15 | 1×2=2 | queues | `#[async_trait] impl Job for X { fn tries(&self) -> u32 { 3 } fn backoff(..) .. async fn handle(&self) }` | `Job` is implemented by the `#[job]` attribute on an inherent impl; options are attribute arguments; `handle` consumes `self`. Default `tries` is 1 (no retry) | `#[derive(Queueable)] pub struct SendWelcomeEmail { pub subscriber_id: i64 }` + `#[job(tries = 3, backoff = ..)] impl SendWelcomeEmail { async fn handle(self) -> laravel::Result<()> { .. } }` | laravel-rust-queue-macros-0.1.4/src/job.rs:20 laravel-rust-queue-macros-0.1.4/src/job.rs:87 laravel-rust-queue-0.1.4/src/queue/worker.rs:21 docs/queues.md:331 |
| 16 | 1×2=2 | auth | Login by hand: look up the user, `Hash::check`, `session.put("user_id", ..)`, 401 checks inline in each handler | Reimplements the guard; no `Auth` facade either. The framework has a session guard, extractors and a middleware | `Authenticated(user): Authenticated<User>` extractor (guest: redirect or 401); `.middleware(Authenticate)`; login with `laravel::auth::Auth` `attempt(..).await` | laravel-rust-http-0.1.4/src/auth/middleware.rs:29 laravel-rust-0.1.4/src/prelude.rs:32 docs/authentication.md:367 |
| 17 | 1×2=2 | requests | `request.session().put(..)` | `Request::session` returns `Result<&Session>` | `request.session()?.put(..)`, or take the `Session` extractor (prelude) | laravel-rust-http-0.1.4/src/session/request.rs:25 laravel-rust-0.1.4/src/prelude.rs:40 |
| 18 | 1×2=2 | auth | `Hash::check(&input.password, &user.password)`, password field as `String` | No `Hash` facade. `laravel::hash::check` is an async free function; `attempt` takes `&Password`, so the form field is `laravel::hash::Password` | `laravel::hash::check(plain, hash).await`; form field `password: laravel::hash::Password` | laravel-rust-core-0.1.4/src/hash/mod.rs:90 laravel-rust-http-0.1.4/src/auth/guard.rs:510 |
| 19 | 1×2=2 | testing | `use laravel::testing::TestClient; TestClient::new(app::configure()).await` | No such type. Tests use `#[laravel::test]` and the application's request methods; needs the lib named `app` and a `src/testing.rs` | `#[laravel::test] async fn status(app: Application) { app.get("/api/status").await.assert_ok(); }`; `assert_invalid(&["email"])` for 422 fields | laravel-rust-0.1.4/src/testing/request.rs:50 laravel-rust-macros-0.1.4/src/testing.rs:64 docs/testing.md:284 (example: research/domains/testing.md:101) |
| 20 | est.×2=2 | routing | `async fn update(Json(input): Json<In>, post: Post)` or `Valid<T>` before another extractor | A body-reading extractor must be the last argument, only one; the error is axum's opaque "can't handle requests" | Body extractor last; `#[laravel::routing::debug_handler]` to get a readable error | laravel-rust-http-0.1.4/src/routing/handler.rs:89 docs/handlers.md:119 |

## Next in line (not in the top 20)

| F×S | Domain | Trap | Source |
|---|---|---|---|
| est.×2 | requests | A type used with `Valid<T>` without `#[validate(anyone\|authenticated\|authorize(..))]` does not compile | laravel-rust-http-0.1.4/src/validation/mod.rs:624 |
| 3×1 | orm | Direct `sqlx` dependency and `sqlx::FromRow` on models (tasks 1, 2, 4); `laravel::db::FromRow` is not SQLx's. Harm masked by earlier errors | laravel-rust-database-0.1.4/src/db/neutral/row.rs:65 |
| 2×1 | bootstrap | `#[async_trait]` assumed in the prelude (tasks 1, 4); the framework's extension points are attributes, not async traits | absent from laravel-rust-0.1.4/src/prelude.rs |
| est.×3 | orm | `DB_CONNECTION` is a connection name (default `postgres`); a mismatched name creates a new connection | laravel-rust-core-0.1.4/src/config/database.rs:105 |
| est.×3 | auth | Guests get `401`, not a redirect, unless the login page is marked `#[page(..)]` | laravel-rust-http-0.1.4/src/auth/pages.rs:37 |

Not a trap (checked): logging through the `log` crate reaches the subscriber (the framework depends on `tracing-log`,
`laravel-rust-0.1.4/Cargo.toml:563`, used in `laravel-rust-0.1.4/src/foundation/logging.rs`); a direct `serde`
dependency is needed for `Deserialize` (the framework does not re-export `serde` publicly).

## PHP reflexes and their equivalents

| PHP Laravel reflex | Laravel Rust | Source |
|---|---|---|
| Facades (`DB::`, `Auth::`, `Hash::`, `Log::`, `Schema::`) | None. Free functions in modules (`laravel::hash::check`, `laravel::queue::dispatch`), extractors (`Auth<U>`, `Session`), `tracing::info!` for logs | laravel-rust-core-0.1.4/src/hash/mod.rs:90 laravel-rust-queue-0.1.4/src/queue.rs:692 docs/logging.md:143 |
| Global helpers `request()`, `auth()`, `session()` | None: take `Request`, `Auth<U>`/`Authenticated<U>`, `Session` as handler arguments. `laravel::config()` exists but panics outside the app context | laravel-rust-0.1.4/src/prelude.rs:32 laravel-rust-0.1.4/src/prelude.rs:40 laravel-rust-core-0.1.4/src/config/mod.rs:167 |
| `$model->dynamic_property`, lazy relations | Typed struct fields; relations are fields that must be eager-loaded (panic otherwise) | laravel-rust-database-0.1.4/src/model/loaded.rs:438 |
| `Model::where('col', $v)` | `Model::query().filter(Model::col.eq(v))`, `&`/`\|`/`!` on conditions | laravel-rust-database-0.1.4/src/db/builder.rs:306 |
| Untyped arrays as DTOs, `$request->input('x')` | `#[laravel::input]` structs with `Valid<T>`; `Query<T>` for the query string | laravel-rust-http-0.1.4/src/validation/mod.rs:3076 laravel-rust-http-0.1.4/src/validation/query.rs:94 |
| Implicit route model binding | Exists: handler argument `post: Post` for `{post}`, 404 when missing | laravel-rust-0.1.4/src/model/route.rs:1 docs/models.md:761 |
| `dd()` / `dump()` | No equivalent; `tracing` macros or std `dbg!` | (absence: no `dd`/`dump` macro in the crates) |
| Config arrays `config('app.x')` | Typed sections (`#[derive(Section)]`, `Section<T>` extractor) | laravel-rust-core-0.1.4/src/config/section.rs:67 docs/configuration.md:96 |
| Container autowiring in constructors | `Inject<T>` extractor / job argument; services registered as singletons or binds | laravel-rust-core-0.1.4/src/container/mod.rs:335 laravel-rust-0.1.4/src/container/registrar.rs:580 |
| Named routes `->name('x')`, `route('x')` | No route names: `route!(handler, params)?` and `redirect!(handler, ..)` take the handler path | laravel-rust-http-0.1.4/src/url.rs:36 laravel-rust-http-0.1.4/src/url.rs:91 |
| `up()`/`down()`, `migrate:rollback` | Forward only: one `migrate` function, no rollback command | laravel-rust-database-macros-0.1.4/src/migrations.rs:114 |
| Artisan signature strings | clap derive through `laravel::console::clap` | laravel-rust-console-0.1.4/src/console/mod.rs:49 |

## Full list

The remaining traps (about 170) stay in each note's "Traps" section, the source for Phase 4's "wrong → right" pairs:
`research/domains/{auth,bootstrap,cli,errors,migrations,orm,queues,requests,routing,testing,views}.md`.

Gap found in this step: route model binding (`laravel-rust-0.1.4/src/model/route.rs`, `docs/models.md:761`) has no
entry in `research/domains/orm.md` or `routing.md`; Phase 4 must cover it, since agents never use it unprompted.
