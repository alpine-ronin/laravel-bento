# Bootstrap and configuration (laravel-rust 0.1.4)

Docs pages: installation.md, development.md, configuration.md, structure.md, prelude.md, lifecycle.md, container.md, context.md, deployment.md. Crates: laravel-rust-0.1.4 (umbrella, `foundation`, `container::Registrar`), laravel-rust-core-0.1.4 (`config`, `container`, `context`), laravel-rust-macros-0.1.4 (`singleton`, `bind`, `once`, `Section`, `config_section`), laravel-rust-http-0.1.4 (`Routing`).

## Crate and layout
- Package `laravel-rust`, library name `laravel` (imports are `laravel::...`). `laravel-rust-0.1.4/Cargo.toml:63`
  - Docs: `docs/installation.md:85`
- The app's own library must be named `app` (`[lib] name = "app"`); `main.rs` calls `app::configure()`. `docs/installation.md:85` `docs/structure.md:80-86`
- Sandbox ground truth (`research/sandbox`): `Cargo.toml` has `laravel-rust = { version = "=0.1.4", features = ["database-sqlite"] }`, `[lib] name = "app"`, edition 2024, `rust-version = "1.99"`. `src/lib.rs` defines `pub fn configure() -> ApplicationBuilder`; `src/main.rs` is `fn main() -> ExitCode { app::configure().run() }`. It compiles and runs with no `.env`.
- Modules holding `#[singleton]`, `#[bind]`, `#[config::section]`, commands, listeners must be declared with `mod` from `lib.rs`, else silently skipped. `docs/structure.md:149` `docs/container.md:301`

## Application and builder
- `laravel::foundation::Application` (also in the prelude) — `pub struct Application` `laravel-rust-0.1.4/src/foundation/mod.rs:106`
- `Application::configure` — `pub fn configure() -> ApplicationBuilder` `laravel-rust-0.1.4/src/foundation/mod.rs:119`
  - Docs: `docs/lifecycle.md:25-32`
- `laravel::foundation::ApplicationBuilder` — `pub struct ApplicationBuilder` `laravel-rust-0.1.4/src/foundation/mod.rs:354`. Not in the prelude: import it to name it as a return type.
- `run` — `pub fn run(self) -> ExitCode` — serves, or runs a console command from argv; prints the startup error and returns `ExitCode::FAILURE`. `laravel-rust-0.1.4/src/foundation/mod.rs:934`
  - Docs: `docs/lifecycle.md:28-32`
- `create` — `pub fn create(self) -> Application` — panics if startup fails; for tests. `laravel-rust-0.1.4/src/foundation/mod.rs:954`
- `try_create` — `pub fn try_create(self) -> Result<Application, StartupError>` `laravel-rust-0.1.4/src/foundation/mod.rs:984`
- `StartupError` — `pub enum StartupError` (variants per subsystem: `Commands`, `Schedule`, `Ticks`, `Session`, ...). `laravel-rust-0.1.4/src/foundation/mod.rs:1300`
- Builder methods, all `self -> Self`, closures `'static` (copied):
  - `with_routing` — `pub fn with_routing(self, configure: impl FnOnce(&mut Routing, &Config) + 'static) -> Self` `laravel-rust-0.1.4/src/foundation/mod.rs:607`
  - `with_services` — `pub fn with_services(self, register: impl FnOnce(&mut Registrar) + 'static) -> Self` `laravel-rust-0.1.4/src/foundation/mod.rs:524`
    - Docs: `docs/container.md:79-85`
  - `with_middleware` — `pub fn with_middleware(self, configure: impl FnOnce(&mut MiddlewareConfig, &Config) + 'static) -> Self` `laravel-rust-0.1.4/src/foundation/mod.rs:637`
  - `with_config` — `pub fn with_config(mut self, configure: impl FnOnce(&mut Config, &Env) + 'static) -> Self` `laravel-rust-0.1.4/src/foundation/mod.rs:492`
  - `with_providers` — `pub fn with_providers(mut self, configure: impl FnOnce(&mut Providers)) -> Self` (note: no `'static`) `laravel-rust-0.1.4/src/foundation/mod.rs:500`
  - `booted` — `pub fn booted<F, Fut, R>(mut self, booted: F) -> Self where F: FnOnce(Container) -> Fut + Send + 'static, Fut: Future<Output = R> + Send + 'static, R: CallbackResult + 'static` `laravel-rust-0.1.4/src/foundation/mod.rs:592`
    - Docs: `docs/container.md:359-371`
  - Others, same shape (`FnOnce(&mut X, &Config)`): `with_events` `:539`, `with_auth` `:567`, `with_logging` `:645`, `with_views` `:652`, `with_errors` `:660`, `with_head` `:683`, `with_commands` `:691`, `with_seeders` `:706`, `with_schedule` `:721`, `with_ticks` `:737` (all `laravel-rust-0.1.4/src/foundation/mod.rs`). `with_migrations` `:749`, `with_schema` `:768` take values.
  - Test-side: `replace_env` `:373`, `for_testing(self, base_path: impl AsRef<Path>)` `:420`, `with_env(self, key: impl Into<String>, value: impl Into<String>)` `:460`, `with_envs` `:481`, `refresh_database` `:827`, `seed` `:854`, `seed_once` `:897` (`laravel-rust-0.1.4/src/foundation/mod.rs`).
- `Application` instance methods: `boot(&self) -> Result<()>` `:145`, `scope<T>(&self, callback: impl AsyncFnOnce() -> T) -> T` `:174`, `resolve<T: ?Sized + Send + Sync + 'static>(&self) -> Inject<T>` (async, panics instead of returning `Result`) `:204`, `config(&self) -> &Config` `:282`, `into_router(self) -> axum::Router` `:327` (`laravel-rust-0.1.4/src/foundation/mod.rs`).
- Startup order: configuration (provider defaults, then config files), providers register, app registers (discovered services, then the `with_*` callbacks), validation; then boot: provider boot, then `booted` callbacks, once.
  - Docs: `docs/lifecycle.md:39-47`
- The builder is inert until `run`/`create`; services built lazily on first ask. `docs/lifecycle.md:25` `docs/lifecycle.md:49`

## Routing builder
- `laravel::routing::Routing` — `pub struct Routing` `laravel-rust-http-0.1.4/src/routing/files.rs:15`; re-exported in `laravel-rust-0.1.4/src/routing.rs:28`.
- `web` — `pub fn web(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self` `laravel-rust-http-0.1.4/src/routing/files.rs:26`; `api` `:33` (prefix `/api`); `routes` `:39`; `assets(&mut self, namespace: &str, files: Embedded)` `:56`
- `health` — `pub fn health(&mut self, path: &str) -> &mut Self` — 200 once booted, 503 if boot failed, runs before middleware, startup fails if it hides a registered route. `laravel-rust-http-0.1.4/src/routing/files.rs:72`
  - Docs: `docs/installation.md:160-169`
- `api_prefix` — `pub fn api_prefix(&mut self, prefix: &str) -> &mut Self` `laravel-rust-http-0.1.4/src/routing/files.rs:78`

## Service providers
- `laravel::foundation::ServiceProvider` — `pub trait ServiceProvider: Send + Sync + 'static` `laravel-rust-0.1.4/src/foundation/provider.rs:66`. Not in the prelude.
  - Docs: `docs/prelude.md:62`
  - `fn config(&self, config: &mut Config, env: &Env)` `:71`; `fn register(&self, app: &mut Registrar)` `:80`; `fn boot(&self, app: &Container) -> impl Future<Output = Result<()>> + Send` `:109` (all default no-op) (`laravel-rust-0.1.4/src/foundation/provider.rs`)
- `laravel::foundation::Providers` — `pub fn add<P: ServiceProvider>(&mut self, provider: P) -> &mut Self` `laravel-rust-0.1.4/src/foundation/provider.rs:192`
- Providers read config via `app.config()`, not `laravel::config()` (not available yet). `docs/configuration.md:145-161` Apps need no provider; `src/app.rs` hooks run after every provider. `docs/lifecycle.md:87`

## Configuration
- `laravel::config()` — `pub fn config() -> std::sync::Arc<Config>` — panics outside the application context (`Context::expect`). `laravel-rust-core-0.1.4/src/config/mod.rs:167`. Re-exported `laravel-rust-0.1.4/src/lib.rs:145`
  - Docs: `docs/configuration.md:133-141`
- `laravel::config::Config` — struct with public section fields (`config.app.name`, `.session`, `.mail`). `laravel-rust-core-0.1.4/src/config/mod.rs:180`
  - Docs: `docs/configuration.md:131-141`
- `Config::section` — `pub fn section<T: Send + Sync + 'static>(&self) -> &T` `laravel-rust-core-0.1.4/src/config/mod.rs:414`; `section_mut` — `pub fn section_mut<T: Clone + Send + Sync + 'static>(&mut self) -> &mut T` `:458` (for `with_config`/providers).
- `laravel::config::Env` — `pub struct Env` `laravel-rust-core-0.1.4/src/config/env.rs:28`
  - `get` — `pub fn get<T>(&self, key: &str) -> Option<T> where T: FromStr, T::Err: fmt::Display` `laravel-rust-core-0.1.4/src/config/env.rs:125`
    - Docs: `docs/configuration.md:106-111`
  - `require` — `pub fn require<T>(&self, key: &str) -> T where T: FromStr + Default, T::Err: fmt::Display` — missing value is recorded and reported at startup (not a panic at the call), `T` must be `Default`. `laravel-rust-core-0.1.4/src/config/env.rs:157`
    - Docs: `docs/configuration.md:117`
  - Invalid or missing required vars stop startup and all are listed. `docs/configuration.md:120-126`
- `#[config::section]` — attribute (`pub fn config_section`, re-exported as `laravel::config::section`) `laravel-rust-macros-0.1.4/src/lib.rs:57` `laravel-rust-core-0.1.4/src/config/mod.rs:84`. Parser: takes no arguments; the function must be non-async, non-generic, safe, have a return type and take 0 or 1 argument (`&Env`). `laravel-rust-macros-0.1.4/src/section.rs:72`
  - Docs: `docs/configuration.md:74-92`
- `#[derive(Section)]` — `laravel::config::Section` derive, attributes `env`, `section`. `laravel-rust-macros-0.1.4/src/lib.rs:51` `laravel-rust-core-0.1.4/src/config/mod.rs:147`. Struct with named fields, no generics. `laravel-rust-macros-0.1.4/src/section.rs:9`
  - `#[env("NAME", ...)]` options as parsed: string literals (names), `required`, `seconds`, `minutes`, `separator = ".."`, `with = path`, `default = expr`. `laravel-rust-macros-0.1.4/src/section.rs:285`
    - Docs: `docs/configuration.md:176-203`
  - `#[section(default = expr)]` is the only other field attribute. `laravel-rust-macros-0.1.4/src/section.rs:139`
  - `required` with a `default` or `Option` field is an error. `laravel-rust-macros-0.1.4/src/section.rs:152`
  - Generates `impl Default`. `laravel-rust-macros-0.1.4/src/section.rs:36`. Sections are auto-registered (inventory), read by type.
    - Docs: `docs/configuration.md:167-193`
- `laravel::config::Section<T>` — `pub struct Section<T>(Arc<T>)`, `Deref<Target = T>`; handler extractor and argument of service functions. `laravel-rust-core-0.1.4/src/config/section.rs:45`
  - Docs: `docs/configuration.md:143`
  - Docs: `docs/configuration.md:143`
- `laravel::config::app::App` helpers: `storage_path(&self, path: impl AsRef<Path>) -> PathBuf` `laravel-rust-core-0.1.4/src/config/app.rs:63`; `public_path` `:69`; `Environment` enum `:97` with `is_local` `:126`, `is_production` `:132`. `APP_BASE_PATH` default `"."` `laravel-rust-core-0.1.4/src/config/app.rs:51`
  - Docs: `docs/configuration.md:251-257`
- `.env` syntax: double quotes for spaces, `${NAME}` interpolation, single quotes keep `$`. `docs/configuration.md:33-39`
- Env vars of note: `APP_ENV` (unset means production, tests always `testing`) `docs/configuration.md:44-51`; `APP_KEY`, `APP_DEBUG`, `APP_URL`, `DATABASE_URL`, `DB_CONNECTION` `docs/installation.md:92-95`; `SERVER_HOST`, `SERVER_PORT`, `SERVER_SHUTDOWN_TIMEOUT`, `SERVER_MAX_CONNECTIONS` `docs/deployment.md:79-82` `docs/deployment.md:115-123`.

## Service container
- `laravel::container::Registrar` — `pub struct Registrar` `laravel-rust-0.1.4/src/container/registrar.rs:66`. Methods below are all in that file.
  - `pub fn singleton<T, F, Fut>(&mut self, factory: F) -> &mut Self where T: Send + Sync + 'static, F: Fn(Container) -> Fut + Send + Sync + 'static, Fut: Future<Output = Result<T>> + Send + 'static` `laravel-rust-0.1.4/src/container/registrar.rs:580`
    - Docs: `docs/container.md:79-85`
  - `pub fn singleton_as<T, F, Fut>(&mut self, factory: F) -> &mut Self` — bounds as `singleton` but `T: ?Sized` and `Fut: Future<Output = Result<Arc<T>>> + Send + 'static` `laravel-rust-0.1.4/src/container/registrar.rs:629`
    - Docs: `docs/container.md:235-239`
  - `pub fn bind<T, F, Fut>(&mut self, factory: F) -> &mut Self` — same bounds as `singleton`; fresh service per ask. `laravel-rust-0.1.4/src/container/registrar.rs:519`
    - Docs: `docs/container.md:116-120`
  - `pub fn bind_as<T, F, Fut>(&mut self, factory: F) -> &mut Self` `laravel-rust-0.1.4/src/container/registrar.rs:548`
  - `pub fn instance<T: Send + Sync + 'static>(&mut self, service: T) -> &mut Self` `laravel-rust-0.1.4/src/container/registrar.rs:452`
    - Docs: `docs/container.md:97`
  - `pub fn instance_as<T: ?Sized + Send + Sync + 'static>(&mut self, service: Arc<T>) -> &mut Self` `laravel-rust-0.1.4/src/container/registrar.rs:487`
  - `pub fn config(&self) -> &Config` `laravel-rust-0.1.4/src/container/registrar.rs:147`
  - `pub fn discover(&mut self, crate_name: &str) -> &mut Self` `laravel-rust-0.1.4/src/container/registrar.rs:675`
  - `pub const fn routing(&mut self) -> &mut Routing` — package routes register before the app's routing callbacks. `laravel-rust-0.1.4/src/container/registrar.rs:329`
- `laravel::container::Container` — `pub struct Container` `laravel-rust-core-0.1.4/src/container/services.rs:466`; `resolve` — `pub async fn resolve<T: ?Sized + Send + Sync + 'static>(&self) -> Result<Arc<T>>` `laravel-rust-core-0.1.4/src/container/services.rs:491`; `config` `:477`. This is the `app` argument of factories, `booted` and `ServiceProvider::boot`.
  - Docs: `docs/container.md:151-156`
- `laravel::resolve` — `pub fn resolve<T: ?Sized + Send + Sync + 'static>() -> impl Future<Output = Result<Inject<T>>> + Send` `laravel-rust-core-0.1.4/src/container/mod.rs:234`
  - Docs: `docs/container.md:342-354`
- `laravel::container::Inject` — `pub struct Inject<T: ?Sized>(Arc<T>)` `laravel-rust-core-0.1.4/src/container/mod.rs:271`; prelude.
  - Docs: `docs/container.md:330-334`
- `#[singleton]` / `#[bind]` — `laravel::container::{singleton, bind}` `laravel-rust-core-0.1.4/src/container/mod.rs:96` `laravel-rust-core-0.1.4/src/container/mod.rs:126`; defined `laravel-rust-macros-0.1.4/src/lib.rs:77` `laravel-rust-macros-0.1.4/src/lib.rs:87`. Not in the prelude. Argument parser: only `as = <type>` (repeatable), else error "expected `as = dyn Trait`". `laravel-rust-macros-0.1.4/src/service.rs:50`
  - Docs: `docs/container.md:303-309`
  - On a function: safe async fn, no generics, returns `laravel::Result<T>`; arguments resolved like a handler's (config sections and injected services). `laravel-rust-macros-0.1.4/src/service.rs:65`
    - Docs: `docs/container.md:275-284`
    - Docs: `docs/container.md:275-284`
  - On a struct: no generics; fields marked `#[inject]` (no arguments) are injected, other fields `Default::default()`. `laravel-rust-macros-0.1.4/src/service.rs:111` `laravel-rust-macros-0.1.4/src/service.rs:163`
- Registering a type again replaces the earlier registration; app services register after packages'. `docs/container.md:263`
- A failed factory returns its error to the asker; the next ask retries. `docs/container.md:89`

## Context
- `laravel::context::Context` — `pub struct Context` `laravel-rust-core-0.1.4/src/context/mod.rs:44`; `Context::current() -> Option<Self>` (`None` outside the application, e.g. in `tokio::spawn`) `laravel-rust-core-0.1.4/src/context/mod.rs:208`
- `pub fn add(key: &str, value: impl Serialize)` `laravel-rust-core-0.1.4/src/context/values.rs:45`
  - `pub fn get<T: DeserializeOwned>(key: &str) -> Option<T>` `laravel-rust-core-0.1.4/src/context/values.rs:79`
  - `pub fn has(key: &str) -> bool` `laravel-rust-core-0.1.4/src/context/values.rs:104`; `pub fn forget(key: &str)` `laravel-rust-core-0.1.4/src/context/values.rs:118`; `pub fn all() -> Map<String, Value>` `laravel-rust-core-0.1.4/src/context/values.rs:149`
  - Hidden variants (kept out of logs): `add_hidden` `laravel-rust-core-0.1.4/src/context/values.rs:61`, `get_hidden` `laravel-rust-core-0.1.4/src/context/values.rs:92`, `forget_hidden` `laravel-rust-core-0.1.4/src/context/values.rs:128`
  - Values must round-trip through serde. Docs: `docs/context.md:45` `docs/context.md:56-73`
  - Docs: `docs/context.md:45` `docs/context.md:56-73`
- `#[laravel::once]` — attribute, takes no arguments; async fn, no generics, no `self`, owned arguments (hashable), result `Clone`. `laravel-rust-macros-0.1.4/src/lib.rs:97` `laravel-rust-macros-0.1.4/src/once.rs:8` `laravel-rust-0.1.4/src/lib.rs:407`
  - Docs: `docs/context.md:84-88`
- `laravel::once` — `pub fn once<F, Fut, T>(compute: F) -> impl Future<Output = T> where F: FnOnce() -> Fut + 'static, Fut: Future<Output = T> + Send + 'static, T: Clone + Send + Sync + 'static` `laravel-rust-core-0.1.4/src/context/once.rs:53`; `once_for<K, F, Fut, T>(key: K, compute: F)` with `K: Hash, F: FnOnce(K) -> Fut + 'static` `laravel-rust-core-0.1.4/src/context/once.rs:108`
  - Docs: `docs/context.md:124-131`
- `laravel::task::spawn` carries the context; `tokio::spawn` does not. `docs/context.md:139-153`
- Helpers that read the context (`laravel::config`, `laravel::resolve`, `laravel::url::route`) panic outside it. `docs/context.md:139-143`

## Prelude
- `laravel::prelude::*` re-exports (copied from `laravel-rust-0.1.4/src/prelude.rs:26-46`): `Authenticated`, `Authorizable`, `Inject`, `HasFeatures`, `OptionalFeatures as _`, `Application`, `IntoResponse`, `Json`, `Query`, `Redirect`, `Request`, `Response`, `StatusCode`, `redirect`, `Params`, `Router`, `Session`, `Str`, `Dates`, `ToSpan`, `Valid`, `data`, `view`, `Enum`, `ErrorContext`, `Newtype`, `OrAbort`, `route` (macro alias for `laravel_http::__route`); with feature `database`: `ModelList as _`, `MorphRelation as _`, `Relation as _`, `DatabaseRules`.
  - Docs: `docs/prelude.md:37-55`
- Not in prelude: `laravel::Result` and `laravel::Error` (`laravel-rust-0.1.4/src/prelude.rs:18`), and also the builder, provider, registrar, container, section and service attributes (import them from their modules).
  - Docs: `docs/prelude.md:62-64`
- Tests use `laravel::testing::prelude::*`. `docs/prelude.md:69-74`

## Cargo features
- `default = ["inertia", "minijinja"]` `laravel-rust-0.1.4/Cargo.toml:113`. Features: `database` `:53`, `database-mysql` `:68`, `database-postgres` `:83`, `database-sqlite` `:98` (each implies `database`), `inertia` `:117`, `minijinja` `:129`, `opentelemetry` `:134`, `redis` `:144`, `reverb` `:150`, `s3`, `search` `:158` (implies `database`), `ses` `:163`, `sqs` `:167`.
- New apps default to `database-postgres`; swap for sqlite/mysql. `docs/installation.md:108` Optional features named in the docs: `database-mysql`, `redis`, `s3`, `sqs`. `docs/development.md:151`

## Canonical example (`lifecycle.md`)
Sandbox minimal app (ground truth, compiled, not a docs excerpt): `src/lib.rs` has `use laravel::foundation::ApplicationBuilder; use laravel::prelude::*;` and `pub fn configure() -> ApplicationBuilder { Application::configure().with_routing(|routing, _| { routing.web(web).health("/up"); }) }` with `fn web(route: &mut Router) { route.get("/", async || "hello from laravel-rust"); }`.

Docs `main` (docs/lifecycle.md:28-32):
```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    app::configure().run()
}
```

## Canonical example: service (`container.md`)
Docs service (docs/container.md:79-85):
```rust
Application::configure().with_services(|app| {
    app.singleton(async |app| {
        let key = &app.config().section::<StripeConfig>().key;

        Ok(Stripe::new(key))
    });
})
```

## Traps
- The Cargo package is `laravel-rust` but the import root is `laravel` (`[lib] name = "laravel"`), and the app's own lib must be named `app`. `laravel-rust-0.1.4/Cargo.toml:63`
  - Docs: `docs/installation.md:85`
- `laravel::Result`/`laravel::Error` are not in the prelude; `use laravel::prelude::*` plus bare `Result` is std's. `laravel-rust-0.1.4/src/prelude.rs:18`
- The builder type, provider trait, registrar, section type and service attributes need explicit imports from the foundation, container and config modules. Only `Application` and `Inject` of the bootstrap types are in the prelude. `laravel-rust-0.1.4/src/prelude.rs:28-30`
- Two different `resolve` on an app handle: `Container::resolve` returns `Result<Arc<T>>` (use `?`), while `Application::resolve` returns `Inject<T>` and panics. `laravel-rust-core-0.1.4/src/container/services.rs:491` `laravel-rust-0.1.4/src/foundation/mod.rs:204`
- Factories take `Container` and return `Result<T>` (not `T`); register `Stripe`, never `Arc<Stripe>`; `singleton` closures are `Fn` (called again after a failed build), so don't move captured state out. `laravel-rust-0.1.4/src/container/registrar.rs:580`
  - Docs: `docs/container.md:102-103`
- `#[singleton]`/`#[bind]` accept only `as = dyn Trait`; the function must return `laravel::Result<T>` and be async without generics. `laravel-rust-macros-0.1.4/src/service.rs:50` `laravel-rust-macros-0.1.4/src/service.rs:65`
- `#[derive(Section)]` already generates `Default`: adding `#[derive(Default)]` conflicts. `#[env(.., required)]` plus `default` or `Option` is a compile error. `laravel-rust-macros-0.1.4/src/section.rs:36` `laravel-rust-macros-0.1.4/src/section.rs:152`
- Config section functions are sync and take at most `&Env`; they are found only if the module is declared (a `mod` line in the config module). `laravel-rust-macros-0.1.4/src/section.rs:72`
  - Docs: `docs/configuration.md:96-101`
- `laravel::config()` panics inside providers' `register`/`config` and outside any task with the context, e.g. a plain Tokio spawn; use `app.config()` in providers. `laravel-rust-core-0.1.4/src/config/mod.rs:167`
  - Docs: `docs/configuration.md:145` `docs/context.md:139`
- `APP_BASE_PATH` in `.env` is ignored (the `.env` is found relative to the base path); set it in the process environment. Unset `APP_ENV` means production, so host checks apply to `APP_URL` only. `docs/configuration.md:257` `docs/configuration.md:44-49`
- `#[laravel::once]` arguments must be owned (no `&str`) and `Hash`; the return type must be `Clone`; closures given to `laravel::once` cannot capture. `laravel-rust-macros-0.1.4/src/once.rs:72` `laravel-rust-core-0.1.4/src/context/once.rs:53`
  - Docs: `docs/context.md:134`
- A forgotten `mod x;` silently disables everything in `x`. `docs/structure.md:149`
- Feature `database` is off by default; default features are only `inertia` and `minijinja`, so model, query and migration APIs need a `database-*` feature. `laravel-rust-0.1.4/Cargo.toml:113` `laravel-rust-0.1.4/src/prelude.rs:21`
- Rust 1.99+ and edition 2024 (async closures `async |app| ..` are used throughout). `docs/installation.md:27-29`

## Docs vs source
- The container docs write a resolve call with `?` inside a factory: valid only because that `app` is a `Container` (`Result<Arc<T>>`); `Application::resolve` returns `Inject<T>`. `laravel-rust-0.1.4/src/foundation/mod.rs:204`
  - Docs: `docs/container.md:151-156`
- Docs say "lifecycle ... `with_services`, `with_routing`, `with_middleware`, `booted`"; the source has many more `with_*` methods (events, auth, logging, views, errors, head, commands, seeders, schedule, ticks, migrations, schema). `laravel-rust-0.1.4/src/foundation/mod.rs:539-768`
- `Registrar::discover` (`laravel-rust-0.1.4/src/container/registrar.rs:675`) and the `Application` methods boot, scope and into_router (lines 145, 174, 327 of the foundation module) are not covered in the bootstrap docs pages.
- `__Registration`, `__Service`, `__Dependency`, `__Injectable` are doc-hidden macro plumbing. `laravel-rust-0.1.4/src/container/mod.rs:5`
- none further; the provider example's `app.routing()` exists (`laravel-rust-0.1.4/src/container/registrar.rs:329`).
