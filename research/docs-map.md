# Laravel for Rust docs map

Targets `laravel-rust` **0.1.4**. Source: the Markdown docs shipped in the crate,
`~/.cargo/registry/src/index.crates.io-*/laravel-rust-0.1.4/docs/` (cited as `docs/<page>.md:<line>`); public pages at
`https://laravel.com/rust/docs/<page>`. Sections follow the docs navigation (`docs/documentation.md`).

How this was made: one Sonnet subagent per navigation group summarised its pages, under the rules below. Then
`research/scripts/check_citations.py` checked every citation line. Of 7,887 backticked names, 50 do not appear in the
cited page; each was reviewed by hand and all are PHP names quoted as contrasts (`orWhere`, `DB::`), argument
placeholders (`msg`, `cond`) or generic words (`Option`, `GET`). Fixed during review: one name the page does not
contain (`blpop` in the Redis section) and three citations that pointed away from the name. About 500 citations
point to the right page but not within 25 lines of the name (`-v` lists them). Every line of every code block is
verbatim from the cited page. Shortcuts the subagents reported: TSX snippets in `inertia.md` are not mapped; a few
long prose lines were read truncated; the tracing canonical pattern elides its function body with `// ...`.

Rules the sections follow: `research/docs-map/FORMAT.md`.

# Getting Started, Architecture Concepts, Frontend

## Installation (`installation.md`)

URL: https://laravel.com/rust/docs/installation

- Purpose: install the toolchain and the Laravel CLI, create an app with `laravel new`, set up the database, run it, health checks.
- Key APIs:
  - `laravel new example-app` creates the app; `--rust` skips the language question (docs/installation.md:71-76).
  - `laravel --version` output must start with `Laravel CLI` (docs/installation.md:60-64).
  - `laravel migrate` creates `users`, `sessions` and queue tables; offers to create a missing database (docs/installation.md:100-106).
  - `laravel dev` starts the app, a queue worker and Vite Plus (docs/installation.md:120-126).
  - `laravel route:list`, `laravel list` run app console commands via the CLI (docs/installation.md:130-136).
  - `npm run check`, `npm run check:fix` frontend format/lint/types (docs/installation.md:138).
  - `.health("/up")` on the routing builder in `src/app.rs` (docs/installation.md:160-169).
  - Env: `DB_CONNECTION`, `DATABASE_URL`, `APP_KEY`, `APP_ENV`, `APP_DEBUG`, `INERTIA_SSR` (docs/installation.md:92-95, 80, 154-155, 150).
- Canonical pattern (docs/installation.md:73-76):
  ```shell
  laravel new example-app
  cd example-app
  ```
- Feature flags / setup:
  - Rust 1.99 or later, Node.js LTS, Git (docs/installation.md:27-29, 37).
  - CLI install: `curl -fsSL https://laravel.com/install.sh | sh`; installs to `~/.laravel/bin` (docs/installation.md:44-54).
  - Database features on `laravel-rust` in `Cargo.toml`: default `database-postgres`, swap for `database-sqlite` or `database-mysql` (docs/installation.md:108).
  - SQLite URL: `sqlite://storage/app/database.sqlite?mode=rwc` (docs/installation.md:110-113).
  - Production: `npm run build` then `cargo run --release`; SSR: `npm run build:ssr` and `node bootstrap/ssr/app.js` (docs/installation.md:145-150).
- Differs from PHP Laravel:
  - Library crate is always named `app`, imports start with `app::` (docs/installation.md:85).
  - New apps default to PostgreSQL, not MySQL/SQLite (docs/installation.md:90).
  - Built on Axum and Tokio (docs/installation.md:22).
  - App rebuilds and restarts on Rust or `.env` change under `laravel dev` (docs/installation.md:126).
- Notes: beta, releases before 1.0 may break APIs and configuration (docs/installation.md:17-18); with `APP_DEBUG` true server errors render a public error page (docs/installation.md:154-155).
- See also: inertia, development, configuration, structure, lifecycle, deployment, encryption, database, migrations, routing, validation, models, testing.

## Development (`development.md`)

URL: https://laravel.com/rust/docs/development

- Purpose: local workflow, Cargo build-artifact and disk-space defaults, and AI-agent support files shipped in new apps.
- Key APIs:
  - `laravel dev` runs server, queue worker and Vite (docs/development.md:26-30).
  - `npm run dev:server`, `npm run dev:queue`, `npm run dev:vite` run one process each (docs/development.md:34-40).
  - `cargo run -- route:list` runs a console command without the CLI (docs/development.md:42-46).
  - `laravel reverb:start` local Reverb server (docs/development.md:53-55).
  - Verification: `cargo test`, `cargo fmt`, `cargo clippy --all-targets`, `npm run types:check`, `npm run check` (docs/development.md:64-70); `npm run check:fix` (docs/development.md:72).
  - `cargo clean --dry-run`, `cargo clean --workspace`, `cargo clean --release`, `cargo clean` (docs/development.md:119-139).
  - `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` prints the installed docs directory (docs/development.md:185-187).
  - Agent files: `AGENTS.md`, `CLAUDE.md` (imports `@AGENTS.md`), `.agents/skills/` with seven skills (docs/development.md:165-174).
- Canonical pattern (docs/development.md:28-30):
  ```shell
  laravel dev
  ```
- Feature flags / setup:
  - `reverb` feature for WebSockets (docs/development.md:51).
  - `.cargo/config.toml` `[build] build-dir = "{cargo-cache-home}/build/laravel-rust"` (docs/development.md:86-89).
  - `Cargo.toml` `[profile.dev] debug = "line-tables-only"` and `[profile.dev.package."*"] debug = false` (docs/development.md:102-108).
  - Optional features named: `database-mysql`, `redis`, `s3`, `sqs` (docs/development.md:151).
- Differs from PHP Laravel:
  - Compiled deps are shared across apps through `build-dir` (docs/development.md:84-95).
  - Bundled version-matched Markdown guides inside the `laravel-rust` crate (docs/development.md:181).
- Notes: plain `cargo clean` deletes the shared build cache for every Laravel app on the machine (docs/development.md:141-142); `laravel` CLI may be absent in some environments (docs/development.md:42).
- See also: console, websockets, testing, deployment (anchor `deploying-to-laravel-cloud`), plus `refresh_database` in testing.

## Configuration (`configuration.md`)

URL: https://laravel.com/rust/docs/configuration

- Purpose: `.env` and typed config files in `src/config/`, reading config, custom config sections, base path, test config.
- Key APIs:
  - `laravel::config()` returns the config; fields like `.app.name`, `.app.env`, `.session`, `.mail` (docs/configuration.md:131-141).
  - `laravel::config::app::Environment` (`Local`, `Staging` shown); `environment.is_local()` (docs/configuration.md:55-67).
  - `#[config::section]` on `fn database(env: &Env) -> Database` (docs/configuration.md:76-92).
  - `Database::from_env(env)`, `database.add_connection(name, ConnectionConfig::new(..))` (docs/configuration.md:78-91).
  - `env.get::<T>("NAME")` returns `Option` (docs/configuration.md:106-111); `env.require("NAME")` (docs/configuration.md:117).
  - `#[derive(Clone, Section)]` with `#[env("NAME", required | default = .. | seconds | minutes | separator = ",")]` (docs/configuration.md:176-203).
  - `Section<T>` handler argument; `laravel::config().section::<T>()` elsewhere (docs/configuration.md:143, 207-229).
  - `laravel::time::ExactDuration` for time fields (docs/configuration.md:174, 188).
  - `app.storage_path(..)`, `app.public_path(..)` (docs/configuration.md:247-248); `APP_BASE_PATH` (docs/configuration.md:251-255).
  - In a `ServiceProvider::register(&self, app: &mut Registrar)`, read `app.config()` instead of `laravel::config()` (docs/configuration.md:145-161).
  - Tests: `app::testing::configure().with_env(key, value).create()` and `#[laravel::test(app = short_sessions)]` (docs/configuration.md:266-277).
- Canonical pattern (docs/configuration.md:133-141):
  ```rust
  use laravel::prelude::*;

  pub async fn show() -> String {
      let config = laravel::config();

      format!("Welcome to {}", config.app.name)
  }
  ```
- Feature flags / setup:
  - Env vars: `APP_ENV` (`local`, `production`; unset means `production`; tests always `testing`) (docs/configuration.md:44-51), `APP_DEBUG` (docs/configuration.md:232-234), `APP_URL`, `APP_BASE_PATH`, `DB_CONNECTION`, `DATABASE_URL`, `DB_MAX_CONNECTIONS` (docs/configuration.md:94), `SESSION_LIFETIME`, `SESSION_DOMAIN` (docs/configuration.md:109-110).
  - `.env` syntax: double quotes for spaces, `${NAME}` interpolation, single quotes to keep `$` (docs/configuration.md:33-39).
  - New config file needs `mod cache;` in `src/config/mod.rs` (docs/configuration.md:96-101).
  - Tests read `.env.testing` when present, plus overrides in `src/testing.rs` (docs/configuration.md:262).
- Differs from PHP Laravel:
  - Every setting is a typed field; a misspelled setting is a compile error (docs/configuration.md:19).
  - Config files are functions with `#[config::section]` returning a section type, not arrays (docs/configuration.md:74-92).
  - Custom sections are structs deriving `Section`, not registered, read by type (docs/configuration.md:167-193).
  - Invalid or missing required env vars stop startup and list every problem (docs/configuration.md:120-126).
  - Unset `APP_ENV` means production (docs/configuration.md:44).
- Notes: `APP_BASE_PATH` in `.env` does not work (docs/configuration.md:257); service providers run before `laravel::config()` is available (docs/configuration.md:145); in production, only requests for the `APP_URL` host and subdomains are answered (docs/configuration.md:49); each test gets its own configuration (docs/configuration.md:262).
- See also: database, migrations, middleware, scheduling, packages, time, http-client, testing, encryption.

## Directory Structure (`structure.md`)

URL: https://laravel.com/rust/docs/structure

- Purpose: layout of a new app: root files, `resources`, `storage`, `tests`, and each `src/` module.
- Key APIs:
  - `Cargo.toml` (keep `[lib]` name `app`), `build.rs` (rebuilds on new migration), `.env`, `package.json`, `vite.config.ts` (docs/structure.md:27-43).
  - `src/app.rs` `configure` function; `src/main.rs` runs it; `src/testing.rs` uses `for_testing` and `refresh_database`; `src/lib.rs` declares modules (docs/structure.md:80-86).
  - `src/routes/` (`web.rs`, `api.rs` prefixed `/api`, `channels.rs`) (docs/structure.md:91).
  - `src/http/handlers`, `src/http/middleware` (`HandleInertiaRequests`) (docs/structure.md:93).
  - `src/models`, `src/config` (`database.rs`, `cors.rs`, `services.rs`), `src/console` (`mod.rs` holds the schedule, example `inspire`), `src/events`, `src/listeners` (`#[listener]`) (docs/structure.md:98, 103, 108-115).
  - Optional modules: `src/jobs/`, `src/mail/`, `src/notifications.rs`, `src/policies/`, `src/services/`, `src/features.rs` (docs/structure.md:122-129).
  - `resources/js/app.tsx`, `resources/js/pages/`, `resources/views/app.html`, `resources/css/app.css`, `resources/images/` (docs/structure.md:50-56).
  - `storage/app/`, `storage/app/public` served at `/storage`, `storage/app/private`, `storage/logs/` (docs/structure.md:61-65).
  - `database/migrations/`, `database/seeders/`, `public/`, `bootstrap/ssr/`, `tests/` (docs/structure.md:34-41).
- Canonical pattern (docs/structure.md:133-143):
  ```rust
  // src/lib.rs
  pub mod jobs;
  ```
  ```rust
  // src/jobs/mod.rs
  mod send_welcome_email;

  pub use send_welcome_email::SendWelcomeEmail;
  ```
- Feature flags / setup: Laravel's `s3` feature for S3-compatible disks; Laravel Cloud Object Storage needs no extra feature (docs/structure.md:63); tests need a PostgreSQL database (docs/structure.md:70).
- Differs from PHP Laravel:
  - Commands, schedule, listeners, jobs, services, feature flags and config sections are found by attributes in any declared module, not registered in `src/app.rs` (docs/structure.md:149).
  - Migrations compile into the binary (docs/structure.md:30).
  - Each file in `tests/` is a separate crate and sees only `pub` modules (docs/structure.md:70).
- Notes: a forgotten `mod` line makes Rust skip the file silently and nothing in it runs (docs/structure.md:149); `console` stays private because tests run commands by name (docs/structure.md:145); Git ignores `target/`, `node_modules/`, `public/build/`, `bootstrap/ssr/`, `.env` (docs/structure.md:22).
- See also: configuration, migrations, seeding, inertia, views, routing, handlers, middleware, models, console, scheduling, events, queues, mail, notifications, authorization, container, feature-flags, filesystem, logging, testing.

## The Prelude (`prelude.md`)

URL: https://laravel.com/rust/docs/prelude

- Purpose: the `use laravel::prelude::*;` import and what it brings in, plus the testing prelude.
- Key APIs:
  - Types: `Request`, `Response`, `Redirect`, `Json`, `Query`, `StatusCode`, `Router`, `Params`, `Session`, `Inject`, `Application`, `Valid`, `Authenticated` (docs/prelude.md:37-40).
  - Macros/functions: `route!`, `redirect!`, `view` function, `data!` (docs/prelude.md:41-42).
  - Derives: `Enum`, `Newtype` (docs/prelude.md:43).
  - Trait methods: `context`, `with_context` on results; `or_abort` on options; `can`, `authorize`; `features`; `Rule::unique`, `Rule::exists`; string helpers such as `snake`; date helpers such as `is_past`; spans such as `5.minutes()`; `with_cookie`, `without_cookie` on responses; `load` on model lists and `with` on a relation (docs/prelude.md:47-55).
  - Testing prelude (`laravel::testing::prelude::*`): `get`, `post` and other request methods, `command`, `assert_database_has`, `json!` (docs/prelude.md:69-74).
- Canonical pattern (docs/prelude.md:13-27):
  ```rust
  use laravel::prelude::*;

  #[laravel::input]
  pub struct Rename {
      name: Option<String>,
  }

  pub async fn store(request: Request) -> laravel::Result<Redirect> {
      let name = request.parse::<Rename>()?.name.or_abort(422)?;

      // ...

      Ok(Redirect::back())
  }
  ```
- Feature flags / setup: none.
- Differs from PHP Laravel: `laravel::Result` and `laravel::Error` are deliberately left out of the prelude so they do not shadow Rust's own (docs/prelude.md:64).
- Notes: the added methods come from traits, so they work only where the prelude is imported (docs/prelude.md:57); other items are imported from their own modules, e.g. `laravel::foundation::ServiceProvider`, `laravel::view::View` (docs/prelude.md:62).
- See also: validation, authentication, urls, responses, views, models, errors, authorization, feature-flags, strings, time, model-relationships, testing.

## Deployment (`deployment.md`)

URL: https://laravel.com/rust/docs/deployment

- Purpose: build a release binary, what ships next to it, production env, running server, workers, scheduler, Laravel Cloud.
- Key APIs:
  - `cargo build --release` and `npm run build` (docs/deployment.md:26-28); `npm run build:ssr` with `INERTIA_SSR=true` (docs/deployment.md:33).
  - `./example-app` serves with no args; `./example-app migrate --force`; `./example-app queue:work`; `./example-app schedule:run`; `./example-app schedule:interrupt`; `./example-app key:generate --show` (docs/deployment.md:74, 131, 142, 150, 156, 63).
  - `middleware.trust_proxies(["10.0.0.0/8"])` inside `.with_middleware(|middleware, _| { .. })` in `src/app.rs` (docs/deployment.md:98-103).
  - Env: `SERVER_HOST`, `SERVER_PORT` (docs/deployment.md:79-82), `SERVER_SHUTDOWN_TIMEOUT` (default 20 seconds) (docs/deployment.md:89), `SERVER_MAX_CONNECTIONS` (default 8,192, `0` disables) (docs/deployment.md:115-123), `QUEUE_CONNECTION=cloud`, `CACHE_STORE` (docs/deployment.md:186, 190).
  - `/up` health route (docs/deployment.md:110).
  - Tick attribute `run_on_shutdown`; `on_one_runner` for scheduled tasks (docs/deployment.md:91, 190).
- Canonical pattern (docs/deployment.md:26-28, 73-75):
  ```shell
  cargo build --release
  npm run build
  ```
  ```shell
  ./example-app
  ```
- Feature flags / setup:
  - Directories next to the binary: `public/`, `resources/views/`, `storage/`, `bootstrap/ssr/` if SSR (docs/deployment.md:40-43).
  - Minimum production env: `APP_ENV=production`, `APP_DEBUG=false`, `APP_KEY=base64:...`, `APP_URL=https://example.com`, `DATABASE_URL=postgres://...` (docs/deployment.md:53-61, lines of the `ini` block after the Environment configuration heading).
  - Default listen address `127.0.0.1:8000`; set `SERVER_HOST=0.0.0.0` in containers (docs/deployment.md:77-82).
  - `APP_BASE_PATH` when the process manager starts elsewhere (docs/deployment.md:45).
  - Cron: `* * * * * cd /path/to/example-app && ./example-app schedule:run >> /dev/null 2>&1` (docs/deployment.md:150).
  - Cloud: `sqs` feature with `QUEUE_CONNECTION=cloud` for managed queues (docs/deployment.md:186); build commands `cargo build --release`, `npm ci && npm run build`; deploy command `example-app migrate --force` (docs/deployment.md:177-184).
- Differs from PHP Laravel:
  - Single binary with migrations built in (docs/deployment.md:24).
  - Views, `public/`, `storage/` are read at runtime from disk, not embedded (docs/deployment.md:38-43).
  - Workers run compiled code, so restart them on every deploy (docs/deployment.md:145).
- Notes: requests running at shutdown timeout get `503` (docs/deployment.md:89); event streams close immediately on shutdown (docs/deployment.md:91); local `storage/` may be erased on deploy, use object storage or S3-compatible disk (docs/deployment.md:47-48); migrate from only one server (docs/deployment.md:134); on Cloud, the Scheduler toggle runs `schedule:run` every minute (docs/deployment.md:190).
- See also: views, configuration (anchor `the-base-path`), middleware (`trusting-proxies`), routing (`the-health-route`), migrations, queues, scheduling, tasks, responses, filesystem, broadcasting, websockets, packages.

## Request Lifecycle (`lifecycle.md`)

URL: https://laravel.com/rust/docs/lifecycle

- Purpose: startup order, boot, and the path a request takes through kernel, middleware, router, handler and response.
- Key APIs:
  - `Application::configure()` builder in `src/app.rs`; `app::configure().run()` in `main` (docs/lifecycle.md:25-32).
  - Builder callbacks: `with_services`, `with_routing`, `with_middleware`, `booted` (docs/lifecycle.md:41, 47).
  - `ServiceProvider` `register` and `boot` (docs/lifecycle.md:39-47, docs/packages.md:54-75).
  - `#[singleton]`, `#[bind]`, `Inject<T>` (docs/lifecycle.md:41, 49).
  - `app::testing::create` in `src/testing.rs` for tests (docs/lifecycle.md:35).
  - Middleware groups `web` and `api`; `HandleInertiaRequests`; `Authenticate` (docs/lifecycle.md:73-74).
- Canonical pattern (docs/lifecycle.md:28-32):
  ```rust
  use std::process::ExitCode;

  fn main() -> ExitCode {
      app::configure().run()
  }
  ```
- Feature flags / setup: none.
- Differs from PHP Laravel: none stated beyond the Rust specifics: builder is inert until `run`, services are built lazily on first ask (docs/lifecycle.md:25, 49), a panicking handler or middleware is turned into an error response without taking down the server (docs/lifecycle.md:80-82).
- Notes:
  - Startup order: configuration (providers defaults, then config files), providers register, app registers (after all providers), then validation that stops startup on e.g. invalid env, conflicting routes, or a task for a missing command (docs/lifecycle.md:39-42).
  - Boot: each provider `boot`, then `booted` callbacks, once; boot error stops the app (docs/lifecycle.md:47).
  - Request: kernel strips forwarded headers unless trusted proxy, assigns request ID and a context (docs/lifecycle.md:59); global middleware reject hosts, answer CORS, trim strings, run before routing so method spoofing works (docs/lifecycle.md:64); no route match serves a `public/` file, then fallback route, then `404` (docs/lifecycle.md:66); route middleware order: group, route's own, handler (docs/lifecycle.md:73-75); `api` group has no middleware until added (docs/lifecycle.md:73).
  - Response goes back through middleware in reverse order; handler errors/panics are rendered first (docs/lifecycle.md:80).
  - Apps need no provider of their own: `src/app.rs` hooks run after every package provider (docs/lifecycle.md:87).
- See also: packages, configuration, container, console, middleware, logging, context, routing, errors.

## Service Container (`container.md`)

URL: https://laravel.com/rust/docs/container

- Purpose: register services once, build lazily, inject by type; trait contracts and shared state rules.
- Key APIs:
  - `Application::configure().with_services(|app| { .. })` (docs/container.md:79-85).
  - `app.singleton(async |app| Ok(..))` async factory, built on first ask (docs/container.md:80-84).
  - `app.instance(value)` register a built value (docs/container.md:97).
  - `app.bind(async |_app| Ok(..))` fresh per ask, inside the request (docs/container.md:116-120).
  - `app.singleton_as`, `bind_as`, `instance_as` for `Arc<dyn Trait>` contracts (docs/container.md:123, 235-239, 256).
  - `app.resolve::<T>().await?` returns `Arc<T>` (docs/container.md:156).
  - `Inject<T>` / `Inject<dyn Trait>` handler argument (docs/container.md:249, 330).
  - `#[singleton]`, `#[bind]` (`laravel::container::{singleton, bind}`), `#[singleton(as = dyn Geocoder)]` (docs/container.md:281-309).
  - `laravel::resolve::<T>().await?` anywhere in the app (docs/container.md:348).
  - `Application::configure().booted(async |app| { .. })` to build at boot (docs/container.md:367-371).
  - `Section<T>` as an argument to attribute factories (docs/container.md:284).
  - `#[laravel::routing::debug_handler]` (docs/container.md:429).
- Canonical pattern (docs/container.md:79-85, 330-334):
  ```rust
  Application::configure().with_services(|app| {
      app.singleton(async |app| {
          let key = &app.config().section::<StripeConfig>().key;

          Ok(Stripe::new(key))
      });
  })
  ```
  ```rust
  pub async fn store(stripe: Inject<Stripe>) -> laravel::Result<Redirect> {
      stripe.charge(2_000).await?;

      Ok(Redirect::back())
  }
  ```
- Feature flags / setup: `async-trait = "0.1"` in `Cargo.toml` and `#[async_trait]` on trait and impls for `dyn` contracts (docs/container.md:169-174).
- Differs from PHP Laravel:
  - Services are resolved by type through `Inject<T>`, not a single state struct like Axum's `State` (docs/container.md:22).
  - The container never binds a struct's traits on its own; the contract is registered separately (docs/container.md:256).
  - Register `Stripe`, not `Arc<Stripe>` (docs/container.md:102-103).
  - Registering the same type again replaces the earlier registration; the app's services register after packages' (docs/container.md:263).
- Notes: if a factory fails, the asker gets the error and the next request retries (docs/container.md:89); services are built on first use, not at boot (docs/container.md:359); singleton fields must hold only shared data, per-request values go through method arguments (docs/container.md:377); a standard `Mutex` lock held across `.await` makes the handler fail to compile with "this function can't handle requests" (docs/container.md:429); modules must be declared or `#[singleton]`/`#[bind]` functions are not seen (docs/container.md:301); stateless domain logic should be plain `pub async fn`, not a singleton (docs/container.md:28).
- See also: configuration (`your-own-config-sections`), testing (`swapping-services`), context, middleware, queues, events, console.

## The Context (`context.md`)

URL: https://laravel.com/rust/docs/context

- Purpose: a Tokio task-local holding the application and per-request or per-command values; log fields; request-scoped memoization.
- Key APIs:
  - `laravel::context::add(key, value)`, `get::<T>(key) -> Option<T>`, `has(key)`, `forget(key)` (docs/context.md:45, 56, 59).
  - `context::add_hidden`, `get_hidden`, `forget_hidden` keep values out of logs (docs/context.md:66-73).
  - `#[laravel::once]` on an async fn: body runs once per request, result cloned; arguments keyed (must be owned and `Hash`) (docs/context.md:84-88, 113-116).
  - `laravel::once(closure)`, `laravel::once_for(key, async |id| ..)` (docs/context.md:124-131).
  - `laravel::task::spawn(async { .. })` carries context and tracing span (docs/context.md:147-153).
  - Helpers reading the context: `laravel::config`, `laravel::url::route`, `laravel::resolve`, `laravel::url::to` (docs/context.md:16, 142).
  - `#[middleware]` with `laravel::http::{Next, middleware}` (docs/context.md:37-48).
- Canonical pattern (docs/context.md:40-48):
  ```rust
  #[middleware]
  pub async fn identify_tenant(request: Request, next: Next) -> Response {
      // `acme.example.com` is the `acme` tenant...
      let tenant = request.host().split('.').next().unwrap_or_default().to_owned();

      laravel::context::add("tenant", tenant);

      next.run(request).await
  }
  ```
- Feature flags / setup: none.
- Differs from PHP Laravel: context is a Tokio task-local, so `tokio::spawn` loses it; use `laravel::task::spawn` (docs/context.md:14, 139-145).
- Notes: adding a key again replaces it (docs/context.md:51); values removed when the request ends; a queued job starts with its dispatcher's values (docs/context.md:61); `once` also memoizes errors until the next request (docs/context.md:90); a once closure cannot capture variables (docs/context.md:134); a helper used outside the context panics with a message naming the helper (docs/context.md:139-143); queued jobs, queued listeners, scheduled tasks and tests taking `Application` each get their own context (docs/context.md:29).
- See also: events (`queued-listeners`), testing (`unit-and-application-tests`), middleware, queues, logging (`adding-context`), tasks, container (`#[bind]` reads context values).

## Inertia (`inertia.md`)

URL: https://laravel.com/rust/docs/inertia

- Purpose: build SPA pages with React (also Vue, Svelte) without a JSON API: handlers render page components with props.
- Key APIs:
  - `inertia::render(component, props) -> Page` (docs/inertia.md:47-49, 176-178); `.with_view_data(key, value)` (docs/inertia.md:145); `.flash(key, value)` (docs/inertia.md:592); `.encrypt_history(true)` (docs/inertia.md:911).
  - `props!` macro: variables by name, `name => value`, quoted dot-path keys, `if`/`else if`/`else`/`if let` blocks (docs/inertia.md:190-223); or any `Serialize` struct (docs/inertia.md:227-234).
  - `inertia::Middleware` trait: `share(&self, request: &Request) -> laravel::Result<Props>`, `error_page(&self) -> Option<&str>`, `root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html>`, `version(&self) -> Option<String>`, `configure(&self, config: inertia::Config) -> inertia::Config` (docs/inertia.md:87-97, 159-163, 899-903, 926-930); `inertia::middleware(HandleInertiaRequests)` appended in `middleware.web(|web| ..)` (docs/inertia.md:104-110).
  - Prop helpers: `inertia::defer(..)` with `.group(..)` and `.rescue()` (docs/inertia.md:254-296); `inertia::optional(..)`, `inertia::lazy(..)`, `inertia::always(value)`, `inertia::merge(value)`, `inertia::once(..)` with `.until(7.days())` and `.fresh_if(cond)`, `inertia::scroll_with(..)`, `inertia::scroll(paginator)`, `.when(cond, |prop| ..)`, `inertia::null()` (docs/inertia.md:213-223, 350-359).
  - Live props: `.live(inertia::on(&event)?)`, `inertia::on_channel::<E>(Channel::private("orders")?)`, `.throttle(5.seconds())`, `Broadcast::broadcast_props` (docs/inertia.md:699, 740, 753, 778-780).
  - Flash and redirects: `inertia::flash(key, value)?`, `Inertia` handler argument with `.flash(..).back()` returning `HttpResponse`, `inertia::location(url)`, `inertia::clear_history()?` (docs/inertia.md:583, 598-604, 636, 906).
  - Errors: `invalid!(name => "..")` from `laravel::validation::invalid` (docs/inertia.md:566-568); `request.inertia()?.render(..)` in an error `.render(|error, request, status| ..)` (docs/inertia.md:826-847); `request.prefetch()` (docs/inertia.md:446).
  - Root view variables: `{{ inertia }}`, `{{ inertia_head }}`, `{{ page }}`, `{{ vite(...) }}`, `{{ vite_react_refresh() }}` (docs/inertia.md:134-140).
  - Testing: `assert_inertia()` with `component`, `url`, `version`, `has`, `missing`, `has_any`, `equals`, `satisfies`, `contains`, `has_count`, `has_count_in`, `deferred`, `flash`, `has_flash`, `missing_flash`, `scope`, `first`, `each`, `etc()`, `reload`, `reload_only`, `reload_except`, `load_deferred_props`, `load_deferred_groups` (docs/inertia.md:973-984, 999-1030).
- Canonical pattern (docs/inertia.md:42-49):
  ```rust
  use laravel::inertia::{self, Page, props};

  use crate::models::Post;

  pub async fn show(post: Post) -> Page {
      inertia::render("Posts/Show", props! { post })
  }
  ```
- Feature flags / setup:
  - Cargo feature `inertia`, enabled by default (docs/inertia.md:71).
  - Env: `INERTIA_SSR=true` (docs/inertia.md:941); `npm run build:ssr` and `node bootstrap/ssr/app.js` for production SSR (docs/inertia.md:944).
  - Pages in `resources/js/pages`; root view `resources/views/app.html` (docs/inertia.md:117, 181).
  - Live props need Inertia client `3.11` or later and `live: echo()` in `createInertiaApp`; `configureEcho({ broadcaster: 'reverb', namespace: false })`; `laravel reverb:start` locally (docs/inertia.md:709-729).
  - Frontend packages named: `@inertiajs/react`, `@inertiajs/react/echo`, `@laravel/echo-react` (docs/inertia.md:266, 712-714).
- Differs from PHP Laravel:
  - Handlers return `Page`; props via `props!` macro or a `Serialize` struct (docs/inertia.md:47, 225-234).
  - Middleware is a trait with defaulted async methods, registered with `inertia::middleware(..)` (docs/inertia.md:79, 107).
  - Prop callbacks cannot borrow handler locals; use `async move` with owned values (docs/inertia.md:261, 386).
  - `PasswordHash` and `RememberToken` do not implement `Serialize` (docs/inertia.md:237).
- Notes:
  - Works only on routes running `HandleInertiaRequests`; `inertia::render` on `api` routes returns a server error (docs/inertia.md:112).
  - Outside debug mode the root view and Vite manifest are cached at startup, restart after rebuilding assets (docs/inertia.md:148).
  - Every prop is visible to the browser (docs/inertia.md:237).
  - Keys keep their written casing; no camelCase conversion (docs/inertia.md:197).
  - After `PUT`/`PATCH`/`DELETE`, `302` is converted to `303` (docs/inertia.md:628); `419` expired pages need a responder with the `X-Inertia` check and `303` (docs/inertia.md:854-881).
  - `merge` props cannot be live (docs/inertia.md:704); all subscribers get identical broadcast payload (docs/inertia.md:788-789).
  - History encryption needs HTTPS or `localhost` (docs/inertia.md:914); redirect after login/logout since `share` reads the user before the handler (docs/inertia.md:400).
  - SSR disabled by default; falls back to client rendering if the SSR server is unreachable; bundle checked once at startup outside debug mode (docs/inertia.md:938-946).
  - `component(...)` assertion verifies the page file exists (docs/inertia.md:971); a scoped assertion closure fails on unasserted props unless `etc()` is called (docs/inertia.md:1004).
  - Asset version defaults to a hash of the Vite manifest (docs/inertia.md:921).
- See also: views, head (`in-inertia-pages`), routing (`view-and-inertia-routes`), middleware, configuration (`debug-mode`), authentication, pagination (`infinite-scroll`), requests, validation, session (`flash-data`), responses, errors, csrf, broadcasting, websockets, testing, encryption.

## Views (`views.md`)

URL: https://laravel.com/rust/docs/views

- Purpose: server-rendered HTML templates in `resources/views`, rendered from handlers.
- Key APIs:
  - `view(name, data) -> View` (docs/views.md:48-50); `view("about", ())` for no data (docs/views.md:53).
  - `data!` macro, or any `Serialize` struct (docs/views.md:102-130).
  - `laravel::view::exists(name)` (docs/views.md:76); `View::render()` returns `Html`, `Html::into_string()` (docs/views.md:91-93).
  - `with_views(|views, config| { views.share(key, value); })` (docs/views.md:145-147); `laravel::view::share(key, value)` per request (docs/views.md:164).
  - `Html::raw(..)` with `.with_html(key, html)` (docs/views.md:184-186).
  - Fragments: `.fragment("results")`, `.fragment_if(cond, "results")` (docs/views.md:239, 251).
  - Packages: `app.views().namespace("billing", laravel::embed!("resources/views"))` (docs/views.md:277); `views.namespace("mail", "resources/mail")` (docs/views.md:284).
  - Engines: `laravel::view::Engine` with `fn render(&self, template: &Template<'_>) -> laravel::Result<Html>`, `app.views().engine("md", Markdown)` (docs/views.md:298-309).
  - `route.view("/about", "about")` (docs/views.md:57).
  - Testing: `assert_view_is`, `assert_view_has`, `assert_view_missing`, `assert_view_present`, `assert_view_where`, `assert_see` (docs/views.md:332-334, 340).
- Canonical pattern (docs/views.md:44-50):
  ```rust
  use laravel::prelude::*;
  use laravel::view::View;

  pub async fn show() -> View {
      view("greeting", data! { name => "James" })
  }
  ```
- Feature flags / setup: `resources/views/*.html`; dot notation for subdirectories (`admin.profile`) (docs/views.md:62-66); package view override at `resources/views/vendor/billing/invoice.html` (docs/views.md:282).
- Differs from PHP Laravel:
  - Templates are Jinja rendered by MiniJinja, `.html` extension, not Blade (docs/views.md:22, 289).
  - Missing view or missing variable gives a `500` (docs/views.md:55).
  - Package templates are embedded in the binary with `laravel::embed!` and referenced as `namespace::name` (docs/views.md:267-282).
  - Data precedence: passed to `view(...)`, then request-shared, then global (docs/views.md:170).
- Notes: views are read from disk at runtime, deploy `resources/views` with the binary (docs/views.md:262); debug mode reloads from disk each render, otherwise compiled once and cached (docs/views.md:260); never pass untrusted input to `Html::raw` (docs/views.md:192-193); `assert_view_*` inspect only data passed directly to `view(...)`, not shared data (docs/views.md:340).
- See also: templates, inertia (`the-root-view`), mail, routing, filesystem, errors, configuration, packages, testing.

## Templates (`templates.md`)

URL: https://laravel.com/rust/docs/templates

- Purpose: Jinja/MiniJinja syntax reference for Laravel views, plus Laravel's template helpers, filters and extension points.
- Key APIs:
  - Always-present variables: `app_name`, `app_url` (docs/templates.md:60).
  - Constructs: `{{ }}`, `{% if/elif/else %}`, `{% for %}` with `loop` and `{% else %}`, `{% set %}`, `{% with %}`, `namespace(..)`, `{% extends %}`, `{% block %}`, `{{ super() }}`, `{% include %}` (with `ignore missing`), `{% macro %}`, `{% call %}`, `{% import %}`, `{% from .. import .. %}`, `{% raw %}`, `{# #}` (docs/templates.md:48, 179-303, 308-377, 384-411, 121, 132).
  - Helpers: `vite(..)`, `vite_react_refresh()`, `csp_nonce()`, `url(..)`, `route(..)`, `vendor_asset(pkg, file)`, `head()`, `csrf_field()`, `csrf_token()`, `error(..)`, `old(..)`, `errors` map, `session(..)`, `feature(..)` (docs/templates.md:485-491, 522, 559-579, 592, 601-611, 630-645, 651, 754).
  - `attributes(attrs).merge(..)`, `.only(..)`, `.except(..)`, `.has(name)`, `.get(name)` (docs/templates.md:416-463).
  - Laravel filters: `js`, `date(format)` with `tz=`, `for_humans`, `compact_for_humans` (docs/templates.md:705-707, 721); MiniJinja filters `safe`, `default`, `tojson`, `items`, etc. (docs/templates.md:674-723).
  - `view::use_csp_nonce(&nonce)`, `view::csp_nonce() -> Option<String>` (docs/templates.md:508, 527).
  - `views.minijinja(|environment| { environment.add_filter(..); environment.add_function(..); })` inside `with_views` (docs/templates.md:735-741); `laravel::view::minijinja` re-export (docs/templates.md:749).
  - Functions: `range`, `dict`, `namespace`, `debug()` (docs/templates.md:758-761).
- Canonical pattern (docs/templates.md:48-57):
  ```html
  <h1>Hello, {{ name }}</h1>
  ```
  ```html
  Hello, {{ name|upper }}. You have {{ orders|length }} orders.
  ```
- Feature flags / setup:
  - Vite entry points must be listed in `input` in `vite.config.ts` (docs/templates.md:491).
  - SRI: `npm install --save-dev vite-plugin-manifest-sri` and `manifestSRI()` in `vite.config.ts` plugins (docs/templates.md:534-548).
  - `minijinja-contrib` crate for extra filters such as `truncate`, `wordcount` (docs/templates.md:749).
  - `csrf_token()`, `csrf_field()`, `session(..)` work only in views for `web` group routes (docs/templates.md:656).
- Differs from PHP Laravel:
  - Jinja syntax (`{{ }}`, `{% %}`, filters with `|`), not Blade directives (docs/templates.md:40).
  - Every `{{ }}` output is HTML-escaped; `safe` filter opts out (docs/templates.md:65-70).
  - Referencing an undefined variable errors instead of rendering empty (docs/templates.md:81).
  - Components are macros with `attrs={}` and `attributes(..)` (docs/templates.md:382, 416-424).
  - `route(..)` names handler paths as printed by `route:list`, such as `posts::show`, not route names (docs/templates.md:562-566).
- Notes:
  - Never use `tojson` inside a double-quoted attribute; use `js` or single quotes (docs/templates.md:112-113).
  - `route(..)` strings are unchecked by the compiler; renames break templates, write HTTP tests rendering views (docs/templates.md:581-582); an ambiguous suffix fails with an error listing matches (docs/templates.md:577).
  - `is defined` treats `None` as defined (docs/templates.md:91).
  - Variables set inside a loop do not persist across iterations, use `namespace` (docs/templates.md:293).
  - In debug mode the error page shows template file and line (docs/templates.md:779).
  - Date filters accept ISO strings serialized by models (docs/templates.md:709).
  - With Vite dev server in debug mode the browser reloads when the Rust app restarts (docs/templates.md:493).
- See also: views, head, csrf, routing (`form-method-spoofing`), validation (`validating-in-a-handler`, `pages-with-several-forms`), session, urls, packages (`assets`, `service-providers`), feature-flags (`sharing-features-with-pages`), time.

## Head (`head.md`)

URL: https://laravel.com/rust/docs/head

- Purpose: build document head metadata (title, description, canonical, Open Graph, Twitter, icons, JSON-LD) server-side for views and Inertia pages.
- Key APIs:
  - `laravel::head::{self, Head}`; `head::merge(impl Into<Head>)` in handler or middleware (docs/head.md:26, 33, 211).
  - `Head::new()` builders: `title`, `description`, `canonical()`, `canonical_with_query([..])`, `canonical_url(..)`, `og_type(OgType::Website)`, `og_site_name`, `og_title`, `og_description`, `og_image(OgImage::new(..).alt(..).size(w, h))`, `twitter_card(TwitterCard::SummaryLargeImage)`, `twitter_title`, `twitter_description`, `twitter_image`, `title_template("%s | ..")`, `exact_title`, `robots(..)` with `Robots::{NoIndex, Follow, None}`, `hidden_from_robots()` (docs/head.md:88-94, 99, 109-111, 128, 151, 180-190).
  - Icons/hints: `theme_color`, `theme_color_for(Media::Dark, ..)`, `icon(Icon::new(..).mime(ImageType::Svg))`, `apple_touch_icon(Icon::new(..).sizes(..))`, `manifest`, `preconnect`, `preload(path, Preload::Font)`, `alternate(lang, url)`, `feed(Feed::atom(..).title(..))`, `meta`, `link(Link::new(rel, href).attr(..))` (docs/head.md:277-293).
  - Pagination: `Head::new().paginated(&products)`; manual: `canonical_with_query(["page"])`, `prev_page`, `next_page` (docs/head.md:310, 316).
  - Structured data: `Head::schema(..)`, `laravel::head::schema::{Article, BlogPosting, Product, Offer, Brand, Breadcrumbs, Faq, Organization, Person, WebPage, WebSite, Thing, Availability, Schema}` (docs/head.md:321-342, 345-360).
  - App level: `.with_head(|head, config| { head.defaults(..); head.errors(..); head.error(status, ..); })` in `src/app.rs` (docs/head.md:87-96, 124-131).
  - Route level: `.with_head(Head::new()..)` on route, group or resource route (docs/head.md:139-158).
  - Templates: `{{ head() }}` in views, `{{ inertia_head }}` in the Inertia root view (docs/head.md:55, 64).
  - Testing: `assert_head()` with `title`, `meta`, `link`, `schema`, `has`, `missing` (docs/head.md:377-382, 386-392).
- Canonical pattern (docs/head.md:25-36):
  ```rust
  use laravel::head::{self, Head};
  use laravel::prelude::*;
  use laravel::view::View;

  use crate::models::Product;

  pub async fn show(product: Product) -> laravel::Result<View> {
      head::merge(Head::new().title(&product.name).description(&product.summary));

      Ok(view("products.show", data! { product }))
  }
  ```
- Feature flags / setup: `serverHead: true` in `createInertiaApp` in `resources/js/app.tsx`; leave out Inertia's client-side `title` callback (docs/head.md:66-73); place `{{ head() }}` right after charset/viewport tags in layout `<head>` (docs/head.md:47-57).
- Differs from PHP Laravel: `From<&Product> for Head` lets `head::merge(&product)` take a model reference (docs/head.md:197-215).
- Notes:
  - Default title template `%s · {app name}`; a `title(..)` set in global defaults renders without the template (docs/head.md:104).
  - Layers, low to high: app name, global defaults, route groups then route, each `head::merge`, then error responses' status reason + `head.errors` + `head.error(status, ..)` (docs/head.md:222-226).
  - Page OG images/videos/audio replace global defaults rather than adding (docs/head.md:228).
  - `og:*` and Twitter tags fall back to title/description/OG values; relative image paths become absolute URLs (docs/head.md:265-267).
  - Error pages omit canonical unless error metadata sets one (docs/head.md:134).
  - Partial reloads omit the `head` prop (docs/head.md:75).
  - Schema with empty values: debug mode fails and reports field path; production logs a warning and omits it (docs/head.md:363).
  - Call `head::merge` before the handler returns; load assets after `{{ head() }}` (docs/head.md:59).
- See also: views, inertia (`the-root-view`, `error-pages`, `lazy-deferred-and-other-props`, `testing-partial-reloads`), templates (`assets-with-vite`), errors, configuration (`debug-mode`), testing (`making-requests`).

# The Basics

Source: `laravel-rust` 0.1.4, `docs/<page>.md` (see `FORMAT.md`).

## Routing (`routing.md`)

URL: https://laravel.com/rust/docs/routing

- Purpose: register routes (closures or handlers) on a `Router` in `src/routes/*.rs`, wired up in `src/app.rs`.
- Key APIs:
  - `pub fn routes(route: &mut Router)`: a route file; `use laravel::prelude::*;` (`docs/routing.md:35-39`).
  - `route.get/post/put/patch/delete/options(uri, handler)` (`docs/routing.md:132-139`); `GET` also answers `HEAD` (`docs/routing.md:141`).
  - `route.on(&[Method::GET, Method::POST], "/search", search::show)`, `route.any(uri, handler)`, `laravel::http::Method` (`docs/routing.md:143-148`).
  - `route.redirect(from, to)` (302), `route.permanent_redirect(from, to)` (301); destination may reuse parameters and `{*slug}` (`docs/routing.md:155-165`).
  - `route.view(uri, "about")`, `route.inertia(uri, "Pricing")` (`docs/routing.md:174-177`).
  - `Application::configure().with_routing(|routing, config| { routing.web(..).api(..).routes(..) })`; `.api_prefix("/api/v1")`; `.health("/up")` (`docs/routing.md:70-76`, `docs/routing.md:83-85`, `docs/routing.md:89-97`, `docs/routing.md:727-733`).
  - Route parameters `{user}`, optional `{year?}` (must be last), wildcard `{*path}`; extracted with `Params<T>` (`Params(id): Params<u64>`, tuple, struct, enum) (`docs/routing.md:197-224`, `docs/routing.md:231-255`, `docs/routing.md:261-282`).
  - Model as handler argument (`post: Post`), `/blog/{post:slug}` for another key, `request.model("post").await?` outside handlers (`docs/routing.md:288-300`).
  - `route!(handler, args...)?` and `redirect!(handler, args...)` (both in prelude), accept `&model` or `key = value` (`docs/routing.md:326-345`); template form `route("posts::show", post)` (`docs/routing.md:351-353`).
  - Groups: `route.prefix("/admin").group(|route| ..)`, `.middleware(M)`, `.without_middleware::<M>()`, `.domain("{account}.example.com")`, `.with_head(Head::new().title(..))` (`docs/routing.md:367-370`, `docs/routing.md:378-408`, `docs/routing.md:414-445`, `docs/routing.md:452-460`).
  - `resource!(photos)`, `resource!(invoices::{index, show})`, `.except([Action::Create, Action::Edit])`, `.shallow()`, `.single()`, `.middleware_for([..], M)`, `.without_middleware_for::<M>([..])`; `laravel::routing::{Action, resource}` (`docs/routing.md:469-476`, `docs/routing.md:515-519`, `docs/routing.md:534-562`, `docs/routing.md:591`, `docs/routing.md:609-620`).
  - `route.fallback(pages::not_found)` (`docs/routing.md:629`).
  - `request.route("name")` (`Option<&str>`-like), `request.route_as::<T>("user")?`, `request.current_route()` with `.uri()`/`.handler()`, `request.route_is(handler)` (`docs/routing.md:657-678`).
  - CORS: `#[config::section] fn cors() -> Cors` in `src/config/cors.rs`, fields `paths, methods, origins, origin_patterns, headers, exposed_headers, max_age, credentials`; `Allowed::Any`, `Allowed::only([..])` (`docs/routing.md:690-720`).
- Canonical pattern:
  ```rust
  use crate::http::handlers::users;

  pub fn routes(route: &mut Router) {
      route.get("/users", users::index);
      route.get("/users/{user}", users::show);
      route.post("/users", users::store);
  }
  ```
  (`docs/routing.md:55-61`)
- Feature flags / setup: route files registered in `src/app.rs` (`docs/routing.md:70-76`); `laravel route:list` with `-v`, `--json`, `--path=admin`, `--handler=users` (`docs/routing.md:186-190`); `APP_URL` governs which hosts are answered in production (`docs/routing.md:437`). No Cargo features named.
- Differs from PHP Laravel:
  - Routes point at handler functions, and links are built from the handler (`route!(users::show, 1)?`), not route names (`docs/routing.md:322-340`).
  - Parameter type is the constraint: a value that doesn't parse gives `404`; enums replace `where` constraints (`docs/routing.md:213`, `docs/routing.md:257-282`).
  - `web` and `api` registered as functions in `src/app.rs`; `/api` prefix added by default, changeable with `api_prefix` (`docs/routing.md:70-87`).
  - `resource!` registers a handler module by function names, with `single`, `shallow`, nesting by module nesting (`docs/routing.md:467-585`).
  - Domain parameters come first in `Params` and in `route!` (`docs/routing.md:424`, `docs/routing.md:439-442`).
- Notes: `request.current_route()` is `None` in global middleware (`docs/routing.md:681`); a fallback only handles URIs under its group's prefix (`docs/routing.md:632`); the health route does not check the database, use a `booted` callback (`docs/routing.md:738-749`); domain routes on hosts other than `APP_URL` need trusted hosts or get `400` in production (`docs/routing.md:436-437`); in file-upload forms put `_method` before file inputs (`docs/routing.md:649`).
- See also: handlers.md, middleware.md, requests.md, responses.md, urls.md, models.md, views.md, inertia.md, head.md, console.md, configuration.md, csrf.md, errors.md.

## Handlers (`handlers.md`)

URL: https://laravel.com/rust/docs/handlers

- Purpose: async functions in `src/http/handlers/<module>.rs` that handle a request; arguments are extractors.
- Key APIs:
  - Handler arguments table: model (e.g. `Post`), `Authenticated<User>`, `Auth<User>`, `Valid<T>`, `Query<T>` (a `#[laravel::query]` struct), `Request`, `Session`, `Params<T>`, `Inject<T>`, `Section<T>`, `Inertia` (`docs/handlers.md:105-117`).
  - `#[laravel::input(fills = Post)]` with `#[validate(authenticated)]` and field `#[validate(required, max_length(255))]` (`docs/handlers.md:30-37`).
  - `laravel::Result<T>`, `laravel::inertia::{self, Page, props}`, `inertia::render("Posts/Index", props! { posts })`, `laravel::model::create`, `create!(Post { ..input }).await?`, `redirect!(show, &post)` (`docs/handlers.md:24-53`).
  - `laravel::model::update`, `update!(user { ..input }).await?`, `Redirect::back()` (`docs/handlers.md:122-141`).
  - `#[debug_handler]` from `laravel::routing::debug_handler` (`docs/handlers.md:151-159`).
- Canonical pattern:
  ```rust
  pub async fn show(post: Post) -> Page {
      inertia::render("Posts/Show", props! { post })
  }

  pub async fn store(Valid(input): Valid<NewPost>) -> laravel::Result<Redirect> {
      let post = create!(Post { ..input }).await?;

      Ok(redirect!(show, &post))
  }
  ```
  (`docs/handlers.md:45-53`)
- Feature flags / setup: declare the module in `src/http/handlers/mod.rs` with `pub mod posts;` (`docs/handlers.md:63-67`). No features named.
- Differs from PHP Laravel:
  - Arguments are extractors built from the request; a failed extractor responds without calling the handler (`docs/handlers.md:101`).
  - Typed input struct with `Valid<T>` instead of `$request->validate()` (`docs/handlers.md:59`).
  - Routes are identified by their handler (`docs/handlers.md:86`).
- Notes: `Valid<T>` and `Request` both read the body, so a handler may take only one and it must be the last argument (`docs/handlers.md:119`); prefer `Query<T>`/`Valid<T>` over Axum's `Query`/`Form`, which skip application error handling (`docs/handlers.md:144`); a wrong argument or order gives "this function can't handle requests", use `#[debug_handler]` (`docs/handlers.md:149-162`).
- See also: routing.md, middleware.md, responses.md, requests.md, validation.md, errors.md, models.md, authentication.md, session.md, container.md, configuration.md, inertia.md.

## Middleware (`middleware.md`)

URL: https://laravel.com/rust/docs/middleware

- Purpose: inspect and filter requests; defined as async functions with `#[middleware]`, registered globally, per route, per group.
- Key APIs:
  - `#[middleware] pub async fn f(request: Request, next: Next) -> laravel::Result<Response>`; `laravel::http::{Next, Request, Response, middleware}`; may return `Response` if infallible (`docs/middleware.md:39-51`).
  - `next.run(request).await`, `response.with_header(name, value)` (`docs/middleware.md:47`, `docs/middleware.md:97`); `laravel::abort!(403)` (`docs/middleware.md:44`); `laravel::abort_unless(cond, 403)?` (`docs/middleware.md:249`).
  - Extra arguments (service, config section, route param, user) go before `request`, e.g. `auth: Auth<User>` (`docs/middleware.md:59-77`).
  - Global: `.with_middleware(|middleware, config| { middleware.append(m); middleware.prepend(m); })` (`docs/middleware.md:109-126`).
  - Routes: `.middleware(M)`, tuple `.middleware((A, B))`, `MiddlewareGroup::new().with(A).with(B)` (`docs/middleware.md:133-168`).
  - Group hooks: `middleware.web(|web| ..)`, `middleware.api(|api| ..)` (`docs/middleware.md:173-182`).
  - Exclude: `.without_middleware::<PreventRequestForgery>()` (`laravel::http::middleware::PreventRequestForgery`); cannot exclude global middleware (`docs/middleware.md:190-209`).
  - Parameters go after `next`; call as `ensure_role(Role::Admin)`; parameter types must be `Clone` (`docs/middleware.md:240-262`).
  - Defaults table: trusted proxies, `SecurityHeaders`, `TrustHosts`, `HandleCors`, `SpoofMethods`, `TrimStrings`, `ConvertEmptyStringsToNull`, `EncryptCookies`, `StartSession`, `PreventRequestForgery` (`docs/middleware.md:269-280`).
  - `middleware.replace(PreventRequestForgery::new().except(["webhooks/*"]))`, `TrimStrings::except(["secret"])`, `middleware.remove::<T>()` (`docs/middleware.md:287-294`).
  - `middleware.trust_proxies(["10.0.0.0/8"])`, `"*"` (`docs/middleware.md:306-312`); `middleware.trust_hosts([..])` (`docs/middleware.md:326-329`).
  - Limits: `LimitBody::megabytes(n)`, `LimitUploads::megabytes(n)`, `bytes(..)`, `none()`; `Timeout::after(2.minutes())`, `Timeout::none()` (`docs/middleware.md:383-411`).
  - `Throttle::per_minute(60)` (`docs/middleware.md:419-421`).
  - `CacheHeaders::new().public().max_age(5.minutes()).etag()`; methods `public, private, no_cache, no_store, must_revalidate, immutable, max_age, s_maxage, etag` (`docs/middleware.md:429-436`).
  - `laravel::http::layer(CompressionLayer::new())` for Tower layers (`docs/middleware.md:447-455`).
- Canonical pattern:
  ```rust
  use laravel::http::{Next, Request, Response, middleware};

  #[middleware]
  pub async fn ensure_token_is_valid(request: Request, next: Next) -> laravel::Result<Response> {
      if request.header("x-api-token") != Some("my-secret-token") {
          laravel::abort!(403);
      }

      Ok(next.run(request).await)
  }
  ```
  (`docs/middleware.md:39-49`)
- Feature flags / setup: registered in `src/app.rs` via `Application::configure().with_middleware(..)` (`docs/middleware.md:112-116`); env vars `SERVER_MAX_INPUT_VARS`, `SERVER_MAX_FILE_UPLOADS` (`docs/middleware.md:379`); `APP_URL` for trusted hosts (`docs/middleware.md:322`); Tower layers need the layer's crate in `Cargo.toml`, e.g. `tower-http` with `compression-gzip` (`docs/middleware.md:447`).
- Differs from PHP Laravel:
  - Middleware is a function with `#[middleware]`, not a class with `handle` (`docs/middleware.md:36`).
  - Parameters are typed function arguments after `next`, not a colon string (`docs/middleware.md:228-260`).
  - Exclusion by type with `without_middleware::<T>()` (`docs/middleware.md:190-195`).
- Notes: the request body is not read until asked, so middleware needing input must load it first (`docs/middleware.md:53-54`); global middleware run before routing and before `StartSession`, so no session or user there (`docs/middleware.md:79`, `docs/middleware.md:223`); order is global, `web`/`api`, groups (outer first), then route (`docs/middleware.md:214-221`); `SecurityHeaders` adds `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff`, global so not excludable per route (`docs/middleware.md:335-344`); defaults 2 MB in-memory body, 16 MB multipart (`413`), 30 s timeout (`503`), 1,000 fields, 20 files (`docs/middleware.md:379`, `docs/middleware.md:403`); `CacheHeaders` only affects successful `GET`/`HEAD`, avoid `public` in the `web` group (`docs/middleware.md:439-442`); `Laravel Cloud` trusts all proxies by default (`docs/middleware.md:314`).
- See also: routing.md, requests.md, responses.md, errors.md, container.md, configuration.md, csrf.md, cookies.md, session.md, rate-limiting.md, packages.md.

## Requests (`requests.md`)

URL: https://laravel.com/rust/docs/requests

- Purpose: read the current request (URL, headers, cookies, input, files) through `Request`, `Query<T>` and `Valid<T>`.
- Key APIs:
  - `Request` handler argument; must be last because the body is read first (`docs/requests.md:32-56`).
  - URL: `request.path()`, `url()`, `full_url()`, `origin()`, `host()`, `is_secure()`, `ip()` (`IpAddr`), `method()` vs `laravel::http::Method`, `resembles("admin/*")` (`docs/requests.md:63-85`); `full_url_with_query([("sort","name")])`, `full_url_without_query(["page"])` (`docs/requests.md:91-95`).
  - Headers: `header("user-agent")` (`Option<&str>`), `bearer_token()`, `headers()` (`HeaderMap`, `get_all`) (`docs/requests.md:104-126`).
  - Negotiation: `accepts(&["text/csv"])`, `prefers(&[..])` (`Option<&str>`), `wants_json()`, `prefetch()` (`docs/requests.md:137-183`); `laravel::http::header`, `Json(posts).into_response()` (`docs/requests.md:145-175`).
  - `request.cookie("theme")` returns `Option<String>`, decrypted on `web` routes (`docs/requests.md:189-192`).
  - `#[laravel::input]` struct + `request.parse()?` (`docs/requests.md:208-222`).
  - `#[laravel::query]` struct + `Query<T>`, `#[default]`, `#[default = 1]`, `request.query::<T>().await?` (`docs/requests.md:249-274`).
  - `request.json()?` for top-level arrays or values, `request.content()` raw body, `.or_abort(400)?` (`docs/requests.md:279-308`).
  - Old input: `request.old::<T>("name")`, `Redirect::back().with_input(&request)` (`docs/requests.md:318-326`).
  - `laravel::http::UploadedFile` (`Option<UploadedFile>`, `Vec<UploadedFile>`), `client_name()`, `size()`, `content_type()`, `extension()`, `client_extension`, `client_content_type`, `bytes().await?`, `path()`, `store("avatars").disk("public").await?`, `store_as(dir, name)` (`docs/requests.md:340-361`, `docs/requests.md:371-375`, `docs/requests.md:396`, `docs/requests.md:410`, `docs/requests.md:419-427`).
  - `Valid<T>` with `#[laravel::input]` + `#[validate(anyone)]` (`docs/requests.md:437-453`).
  - Middleware input: `request.load_input().await?`, `request.transform_input(|input| ..)`, `#[transform(lowercase)]`/`#[transform(uppercase)]` (`docs/requests.md:476-478`, `docs/requests.md:496-500`, `docs/requests.md:506`).
- Canonical pattern:
  ```rust
  #[laravel::input]
  pub struct NewUser {
      name: String,
      email: String,
      #[serde(default)]
      subscribe: bool,
  }

  pub async fn store(request: Request) -> laravel::Result<Redirect> {
      let user: NewUser = request.parse()?;

      // Store the user...

      Ok(redirect!(users::index))
  }
  ```
  (`docs/requests.md:208-222`)
- Feature flags / setup: env var `SERVER_MAX_FILE_UPLOADS` (`docs/requests.md:363`); `LimitUploads::megabytes(100)` middleware for larger uploads (`docs/requests.md:363`). No Cargo features named.
- Differs from PHP Laravel:
  - Input is read into a typed struct (`parse`, `Valid<T>`, `Query<T>`) rather than `$request->input('x')`; query string does not bleed into body structs (`docs/requests.md:203`).
  - `Request` reads the body up front; `Query<T>` does not, so it may sit anywhere in the arguments (`docs/requests.md:46`, `docs/requests.md:274`).
  - Middleware does not see body input until `load_input()` (`docs/requests.md:461`).
- Notes: `Valid<T>` and `request.parse()` read only named fields (`docs/requests.md:279`); `parse` failure gives `InvalidInput` (redirect for browsers, `422` otherwise) (`docs/requests.md:229`); a required `Query<T>` field that is missing gives `400` (`docs/requests.md:272`); `content()` returns `None` for `multipart/form-data` (`docs/requests.md:301`); `content_type`/`extension` are sniffed from bytes and are `None` for text formats like CSV (`docs/requests.md:377`); never trust `client_name`, `client_extension`, `client_content_type` (`docs/requests.md:379-380`); uploads are deleted after the request unless stored (`docs/requests.md:416`); defaults 16 MB / 20 files, `413` over (`docs/requests.md:363`); Inertia apps don't need old input (`docs/requests.md:328-329`); default middleware trim strings and turn empty strings to `null` for query and body (`docs/requests.md:231`).
- See also: routing.md, middleware.md, validation.md, errors.md, cookies.md, session.md, filesystem.md, inertia.md.

## Validation (`validation.md`)

URL: https://laravel.com/rust/docs/validation

- Purpose: describe input as a struct with `#[validate(..)]` rules; the handler only runs when the input passes.
- Key APIs:
  - `#[laravel::input]` (derives `Deserialize` and `Validate`), `#[laravel::input(fills = Post)]` for a fill struct, `Valid<T>` (last argument) (`docs/validation.md:67-81`, `docs/validation.md:93-106`).
  - Who may submit, required on every request-validated type: `#[validate(anyone)]`, `#[validate(authenticated)]`, `#[validate(authorize(PostPolicy::update, route("post")))]`, or `impl ValidatesRequest` with `authorize(request: &Request) -> laravel::Result<bool>` and optional `rules(&self, request, rules: Rules)`; `laravel::validation::{Rule, Rules, ValidatesRequest}`; `rules.field("name", [Rule::max_length(..)])` (`docs/validation.md:86`, `docs/validation.md:445-486`, `docs/validation.md:529-577`).
  - `laravel::validation::ValidRequest<T>` with `.into_parts()`, `.request()` (`docs/validation.md:114-128`).
  - `Option<T>`, `laravel::validation::Sometimes<T>` (`Missing`/`Present`, `present()`, `is_missing()`, `is_null()`) (`docs/validation.md:133-176`).
  - `#[derive(Enum)]` and `#[derive(Newtype)]` fields (`docs/validation.md:181-216`).
  - `#[transform(lowercase)]`, `#[transform(uppercase)]` (`docs/validation.md:221-244`); `bail` (`docs/validation.md:249-256`); `label = ".."`, `.message("..")`, `invalid = ".."`, `each(..).label("tag")` (`docs/validation.md:1669-1729`).
  - `#[validate(anyone, form = "login")]`, hidden `_form` field (`docs/validation.md:353-366`, `docs/validation.md:440`).
  - In a handler: `request.validate::<T>().await?`, `laravel::validation::ValidationError::{Invalid(errors), Failed(error)}`, `view(..).with_errors(errors).with_input(&request).fragment("form").with_status(..)` (`docs/validation.md:645-680`).
  - `laravel::validation::invalid!(field => "msg")`, `InvalidInput::new()`, `.add(field, msg)`, `.is_empty()`, `redirect!(..).with_errors(errors)` (`docs/validation.md:692-775`).
  - Outside a request: `#[derive(Validate)]`, `post.validate().await`, `errors.errors()`, `#[derive(Validate, Fill)] #[fills(Post)]` (`docs/validation.md:784-849`).
  - Lenient filters: `#[laravel::query]` + `Query<T>`, `#[default]`, `#[default = value]` (`docs/validation.md:871-893`).
  - Rule tables: text and choices (`min_length, max_length, one_of, not_one_of, confirmed, same, different, alpha, alpha_num, alpha_dash, ascii, lowercase, uppercase, starts_with, ends_with, doesnt_start_with, doesnt_end_with, digits, digits_between, min_digits, max_digits`) (`docs/validation.md:925-948`); numbers (`min_value, max_value, between, gt, gte, lt, lte, decimal, multiple_of`) (`docs/validation.md:955-966`); dates (`date, datetime, date_format, timezone, after, after_or_equal, before, before_or_equal, date_equals, after_today, today_or_after, before_today, today_or_before`) (`docs/validation.md:1015-1029`); formats (`email, url, uuid, ulid, ip, ipv4, ipv6, mac_address, hex_color, json, base64, regex, not_regex`) (`docs/validation.md:1101-1117`); presence (`required, filled, present, missing, prohibited, accepted, declined`) (`docs/validation.md:1167-1175`); files (`file, image, mimes, extensions, min_kilobytes, max_kilobytes`) (`docs/validation.md:1458-1465`); lists (`min_items, max_items, distinct, contains, doesnt_contain, list`, `each(..)`) (`docs/validation.md:1642-1649`); maps (`allowed_keys, required_keys`) (`docs/validation.md:1595`).
  - Database rules: `unique(Post::title)`, `exists(Category::id)`, `exists("categories", "id")`, `unique(User::email, ignore = user)`, `ignore = route("team")`, `filter = Category::archived_at.is_null()`, `route::<Project>("project")`, `Rule::unique(..).ignore(id).filter(..)` (builders go in a tuple, not an array) (`docs/validation.md:1202-1360`).
  - Passwords: `password`, `password(min = 12, symbols)`, `current_password`, `laravel::hash::Password`, `laravel::validation::PasswordRule::min(8).letters().mixed_case().numbers()` (also `max`, `symbols`) registered with `app.instance(..)` in `with_services` (`docs/validation.md:1367-1425`).
  - Conditional rules: `required_if, required_unless, required_with, required_with_all, required_without, required_without_all, required_if_accepted, required_if_declined, prohibited_if, prohibited_unless, prohibited_if_accepted, prohibited_if_declined, prohibits, accepted_if, declined_if`; also `present_if/unless/with/with_all`, `missing_if/unless/with/with_all` (`docs/validation.md:1490-1508`).
  - Custom rules: `impl ValidationRule { async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> }`, `field.reject(msg)`, `field.get("other")`, `field.value`, `field.name`, `field.input`, `Message::new(..).with("k", v)`, `Rule::custom(Slug)`, `implicit()` (`docs/validation.md:1739-1808`).
  - Testing: `assert_invalid(&[..])`, `assert_invalid_messages(&[(..)])`, `assert_valid(&[..])`, `assert_invalid_in("login", &[..])`, `.from("/posts/create")`, `assert_redirect_back_with_errors`, `assert_session_has_input`, `#[laravel::test]` (`docs/validation.md:1859-1883`).
- Canonical pattern:
  ```rust
  #[laravel::input(fills = Post)]
  #[validate(anyone)]
  pub struct StorePost {
      #[validate(required, max_length(255), unique(Post::title))]
      title: String,
      #[validate(required)]
      body: String,
  }

  pub async fn store(Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
      let post = create!(Post { ..form }).await?;

      Ok(redirect!(show, post.id))
  }
  ```
  (`docs/validation.md:74-81`, `docs/validation.md:101-105`)
- Feature flags / setup: none named; password defaults via `PasswordRule` in `src/app.rs` `with_services` (`docs/validation.md:1381-1388`); MiniJinja templates read `error('title')`, `old('title', '')`, `errors`, `form_errors` (`docs/validation.md:319-342`, `docs/validation.md:403-420`); Inertia gets an `errors` prop and `errorBag` on `<Form>` (`docs/validation.md:287`, `docs/validation.md:370`).
- Differs from PHP Laravel:
  - Rules are attributes on a typed struct, not arrays passed to `validate()`; the struct field type is itself a check (`docs/validation.md:88`, `docs/validation.md:1717`).
  - A type validated from a request must declare `anyone`/`authenticated`/`authorize`, else it does not compile (`docs/validation.md:86`).
  - Custom rules are any Rust expression implementing `ValidationRule`, no registration (`docs/validation.md:1736`).
  - Fill structs restrict which columns a request may write (`docs/validation.md:111`).
- Notes: `Valid<T>` and `Request` cannot both be taken, use `ValidRequest<T>` (`docs/validation.md:114`); ordinary rules skip missing fields and blank strings, add `required` (`docs/validation.md:145`, `docs/validation.md:920`); when a presence rule fails the field's later rules are skipped (except `prohibited`) (`docs/validation.md:1177`); `gt/gte/lt/lte` name another field only (`docs/validation.md:981`); `mimes("csv")` rejects every CSV, use `extensions` (`docs/validation.md:1469`); `each(exists(..))` is one query per item, limit with `max_items` and `bail` (`docs/validation.md:1220`); `ignore = user` needs a session or request guard (`docs/validation.md:1265`); Rust regex has no look-around or backreferences (`docs/validation.md:1162`); `datetime-local` inputs can't pass `datetime` (`docs/validation.md:1066-1067`); dates compare against UTC today (`docs/validation.md:1045`); conditional rules reference fields by Rust name, rules added in code by request name (`docs/validation.md:1539-1551`); old input excludes `Password` fields and `password`, `password_confirmation`, `current_password` (`docs/validation.md:348`); `LimitUploads` must exceed the largest `max_kilobytes` (`docs/validation.md:1471`); response kinds: redirect back (web/Inertia), `422` JSON (JSON/api), `422` page (no session) (`docs/validation.md:261-266`).
- See also: requests.md, errors.md, middleware.md, models.md, authorization.md, authentication.md, hashing.md, templates.md, inertia.md, queries.md, database.md, time.md, testing.md.

## Responses (`responses.md`)

URL: https://laravel.com/rust/docs/responses

- Purpose: what handlers return: strings, JSON, views, Inertia pages, redirects, files, streams.
- Key APIs:
  - Plain string; `Json<T>` for any `Serialize` (also `Json(serde_json::json!({..}))`, models via `Json(users)`); `#[serde(skip)]` hides fields (`docs/responses.md:41-96`).
  - `view("about", data! { company => "Laravel" })` returning `laravel::view::View`; `laravel::view::Html::raw(..)` (`docs/responses.md:103-119`).
  - `inertia::render("Posts/Show", props! { post })` returning `Page` (`docs/responses.md:127-135`).
  - `laravel::http::{Created, NoContent}`; `Created(post).with_header("location", location)` (`docs/responses.md:146-190`).
  - `(StatusCode, body)` tuple, `with_status(StatusCode | number)`, `with_header`, `with_headers([..])`, `.into_response()`, `laravel::Result<Response>` (`docs/responses.md:198-247`).
  - Cookies: `.with_cookie(("theme", "dark"))`, `.without_cookie("theme")` (`docs/responses.md:255-265`).
  - Redirects: `Redirect::to(path)`, `Redirect::back()`, `redirect!(handler, &model)`, `.with_query([("tab","comments")])`, `.with_fragment("reply")`, `Redirect::route(handler, params)`, `.with("status", "msg")` (flash), `Redirect::intended(dashboard::show, ())`, `.status(303)`, `.permanent()` (`docs/responses.md:274-362`).
  - Files: `laravel::http::File::download(path).name(..)`, `File::new(path)`, `.content_type(..)`, `.delete_after_send()` (`docs/responses.md:378-419`); `laravel::http::Download::new(name, contents)`, `Download::try_stream`, `Download::stream` (`docs/responses.md:431-465`).
  - Streams: `laravel::http::Streamed::channel(async |sender| { sender.send(..).await?; Ok(()) })`, `.content_type(..)`, `Streamed::new(stream)`; `laravel::stream::StreamExt`, `stream!` (`docs/responses.md:475-509`); `laravel::http::JsonStream::try_new(User::query().cursor())`, `.key("users")`, `JsonStream::new` (`docs/responses.md:545-562`).
  - Event streams: `laravel::http::sse::{EventStream, Event}`, `EventStream::channel`, `EventStream::new`, `Event::new("name", data)`, `.end_with(..)`, `.without_end_event()` (`docs/responses.md:597-672`).
  - Custom response: `impl IntoResponse for T { fn into_response(self) -> Response }` (`docs/responses.md:683-692`).
  - Testing: `laravel::testing::prelude::*`, `#[laravel::test]`, `app.get(..).await.assert_ok().assert_header(..)`, `assert_redirect_to(..)` (`docs/responses.md:702-715`).
- Canonical pattern:
  ```rust
  pub async fn health() -> Json<Health> {
      Json(Health {
          status: "ok",
          version: "1.0.0",
      })
  }
  ```
  (`docs/responses.md:60-65`)
- Feature flags / setup: frontend streaming hooks `useStream`, `useJsonStream`, `useEventStream` from `@laravel/stream-react` or `@laravel/stream-vue`, installed with `npm install @laravel/stream-react` (`docs/responses.md:511-515`, `docs/responses.md:564`, `docs/responses.md:639`); `useStream` sends `POST` and reads the CSRF token from the `XSRF-TOKEN` cookie (`docs/responses.md:517`). No Cargo features named.
- Differs from PHP Laravel:
  - Return types are real types (`Json<T>`, `Redirect`, `View`, `Page`, `File`), and branches that return different kinds need `.into_response()` (`docs/responses.md:234`).
  - Redirect to routes is `redirect!(handler, ..)` (`docs/responses.md:293-308`).
  - A header you attach replaces an existing header of the same name (`docs/responses.md:216`).
- Notes: `Redirect::with` needs the `web` middleware group (session) (`docs/responses.md:336`); for Inertia use `inertia::flash` (`docs/responses.md:338`); Inertia turns `302` into `303` after `PUT`/`PATCH`/`DELETE` (`docs/responses.md:365`); never build a `File` path from untrusted input (`docs/responses.md:401-402`); missing file gives `404` (`docs/responses.md:399`); `public/` files are served without a route (`docs/responses.md:422-423`); the session is saved before the streamed body is sent, so change it before returning (`docs/responses.md:506-507`); `Streamed` defaults to `text/plain` (`docs/responses.md:492`); a failed stream closes abruptly after being reported (`docs/responses.md:490`, `docs/responses.md:562`, `docs/responses.md:627`); event streams end with an `update` event containing `</stream>` and send a comment every 15 seconds (`docs/responses.md:651`, `docs/responses.md:675`).
- See also: views.md, inertia.md, models.md, validation.md, session.md, cookies.md, errors.md, urls.md, routing.md, filesystem.md, testing.md, redis.md, prelude.md.

## URL Generation (`urls.md`)

URL: https://laravel.com/rust/docs/urls

- Purpose: build absolute URLs to routes, paths and package assets; create and validate signed URLs.
- Key APIs:
  - `route!(handler, params...)?` (prelude), positional or `key = value`; unmatched named params become the query string; quoted keys such as `"utm-source" = "newsletter"`; `None` for trailing optional params (`docs/urls.md:35-78`).
  - `url::route(handler, params)` function form (`docs/urls.md:45`).
  - Domain parameters are passed first and explicitly: `route!(users::show, "acme", 42)?` or `account = "acme", user = 42` (`docs/urls.md:83-93`).
  - Models: pass `&post`; uses primary key, custom `route_key`, or the column named in `{post:slug}`; `laravel::url::RouteParam` trait with `fn to_route_param(&self) -> String` for your own types (`docs/urls.md:98-142`).
  - `laravel::url::to("/about")`; `url::vendor_asset("inspire", "inspire.css")` (`docs/urls.md:147-162`).
  - Current URL: `request.url()`, `request.full_url()`, `request.session()?.previous_url()` (`docs/urls.md:168-180`).
  - Signed: `url::signed_route(handler, params)?`, `url::temporary_signed_route(handler, 30.minutes(), 42)?`, middleware `laravel::http::middleware::ValidateSignature` and `ValidateSignature::ignore([..])`, `request.has_valid_signature()`, `laravel::url::InvalidSignature::{Expired, Incorrect}` (`docs/urls.md:189-244`, `docs/urls.md:260-275`).
  - Custom invalid-signature response: `.with_errors(|errors, _| { errors.render(|invalid: &InvalidSignature, _request, status| ..) })` (`docs/urls.md:267-275`).
- Canonical pattern:
  ```rust
  use laravel::prelude::*;

  let url = route!(users::show, 1)?; // "http://example.com/users/1"
  ```
  (`docs/urls.md:40-42`)
- Feature flags / setup: `APP_URL` used outside a request (queued jobs, console) (`docs/urls.md:26-30`); `APP_KEY` required for signing (`docs/urls.md:207`); `APP_SIGNED_URL_IGNORE=utm_source,utm_campaign,fbclid` (`docs/urls.md:247-251`). No Cargo features named.
- Differs from PHP Laravel:
  - Links reference handler functions, not route names; renaming or removing a handler is a compile error (`docs/urls.md:35`).
  - `route!` returns `laravel::Result` (`docs/urls.md:45`).
  - Templates use the handler path as a string: `{{ route("users::show", user) }}` (`docs/urls.md:47`).
- Notes: domain parameters are never inferred from the current request (`docs/urls.md:83`); `signature` and `expires` query names are reserved (`docs/urls.md:207`); the signature covers the URL, not the body, so read signed values via route params or `Query<T>`/`request.query()`, never `Valid<T>`/`request.parse()` (`docs/urls.md:236-237`); ignored params are not covered by the signature (`docs/urls.md:253`); behind a TLS-terminating load balancer trust the proxy or `https` signatures fail (`docs/urls.md:255`); invalid signature gives a generic `403` page (`docs/urls.md:260`).
- See also: routing.md, prelude.md, templates.md, responses.md, models.md, packages.md, session.md, requests.md, middleware.md, errors.md, time.md, queues.md, console.md.

## Session (`session.md`)

URL: https://laravel.com/rust/docs/session

- Purpose: per-user state across requests via the `Session` extractor; `StartSession` loads and saves it on `web` routes.
- Key APIs:
  - `Session` handler argument (prelude); `request.session()` returns `laravel::Result<&Session>` (`docs/session.md:128-140`).
  - Read: `get::<T>(key)` (`Option<T>`, dot notation), `has`, `exists`, `pull`, `all` (`docs/session.md:148-174`).
  - Write: `put(key, value)` (dot notation builds nested objects) (`docs/session.md:179-198`).
  - Flash: `flash(key, value)`, `reflash()`, `keep([..])`, `now(key, value)`; `Redirect::to(..).with("status", "..")` (`docs/session.md:203-234`).
  - Delete: `forget(key)`, `flush()` (preserves the CSRF token) (`docs/session.md:239-245`).
  - `regenerate()?`, `invalidate()?` (both also generate a new CSRF token) (`docs/session.md:250-262`).
  - Migration: `laravel::session::table!();` or hand-written `tx.schema().create("sessions", |table| ..)` (`docs/session.md:61-84`).
  - Config: `#[config::section] fn session(env: &Env) -> Session` with `Lottery::odds(1, 50)` and `..Session::from_env(env)` in `src/config/session.rs` (`docs/session.md:92-105`).
  - Custom store: `laravel::session::{Identity, SessionStore, Write}`, methods `read`, `write`, `destroy`, optional `collect_garbage`, `destroy_others`; register with `app.sessions().extend("memcached", |_app| async { Ok(MemcachedStore {}) })` in `with_services` (`docs/session.md:267-322`).
  - Testing: `.with_session(json!({..}))`, `assert_session_has`, `assert_session_missing`, `assert_session_present` (`docs/session.md:327-342`).
- Canonical pattern:
  ```rust
  pub async fn show(session: Session) -> String {
      let theme: Option<String> = session.get("theme");

      format!("You're using the {} theme", theme.as_deref().unwrap_or("light"))
  }
  ```
  (`docs/session.md:133-137`)
- Feature flags / setup: Cargo feature `redis`: `laravel-rust = { version = "0.1", features = ["database-postgres", "redis"] }` (`docs/session.md:112-115`); env vars `SESSION_DRIVER` (`database`, `redis`, `file`, `cookie`, `memory`), `SESSION_LIFETIME`, `SESSION_ENCRYPT`, `SESSION_COOKIE`, `SESSION_DOMAIN`, `SESSION_SECURE_COOKIE`, `SESSION_SAME_SITE`, `SESSION_EXPIRE_ON_CLOSE`, `SESSION_CONNECTION`, `SESSION_TABLE` (`docs/session.md:26-52`, `docs/session.md:88`, `docs/session.md:123`); `SESSION_DRIVER=memcached` for a custom driver (`docs/session.md:311`).
- Differs from PHP Laravel:
  - `Session` is a handler argument, not a facade or helper (`docs/session.md:128`).
  - `get` deserializes into the requested type and returns `None` on a type mismatch (`docs/session.md:148`).
  - Default driver is `cookie` when `SESSION_DRIVER` is unset, but new applications use `database` (`docs/session.md:26`, `docs/session.md:33`).
- Notes: taking `Session` on a route without `StartSession` (such as `api`) fails with a server error (`docs/session.md:140`); the session is saved after the handler returns and before the body is sent, so change it before returning a stream (`docs/session.md:142-143`); `cookie` driver is limited by the 4 KB browser cookie limit, and in debug mode and tests an oversize session fails the request (`docs/session.md:54`); with the `cookie` driver an old session cookie stays valid until it expires after `regenerate`/`invalidate` (`docs/session.md:262`); the sessions table is cleaned by a lottery of 2 in 100 requests (`docs/session.md:90`); Redis sessions use a separate database from cache by default (`docs/session.md:123`); `write` with `Write::Existing` must only update an existing session (`docs/session.md:306`); tests use the `memory` driver (`docs/session.md:327`).
- See also: middleware.md, responses.md, csrf.md, authentication.md, database.md, migrations.md, redis.md, lottery.md, container.md, packages.md, testing.md.

## Cookies (`cookies.md`)

URL: https://laravel.com/rust/docs/cookies

- Purpose: read incoming cookies from `Request`, attach outgoing cookies to responses; `web` group encrypts them.
- Key APIs:
  - `request.cookie("theme")` returns `Option<String>`, decrypted on `web` routes, `None` if tampered (`docs/cookies.md:22-34`).
  - `.with_cookie(("theme", "dark"))` on any response type; replaces a cookie with the same name, path and domain (`docs/cookies.md:39-57`).
  - `laravel::cookie::{Cookie, SameSite}`, `Cookie::new(name, value)` with `max_age(span)`, `expires(time)`, `forever()` (400 days), `path`, `domain`, `secure(bool)`, `http_only(bool)`, `same_site(SameSite::{Lax, Strict, None})` (`docs/cookies.md:62-84`).
  - `.without_cookie("tour")`, or `.without_cookie(Cookie::new("tour", "").path("/admin"))` (`docs/cookies.md:91-107`).
  - `laravel::cookie::EncryptCookies::except(["theme"])` with `middleware.replace(..)` (`docs/cookies.md:122-130`).
  - Testing: `.cookie("theme", "dark")`, `assert_cookie`, `assert_cookie_expired`, `with_cookies_from` (`docs/cookies.md:146-159`).
- Canonical pattern:
  ```rust
  pub async fn update() -> Response {
      Response::new("Saved").with_cookie(("theme", "dark"))
  }
  ```
  (`docs/cookies.md:44-46`)
- Feature flags / setup: encryption uses the application's encryption key (`docs/cookies.md:112`); new cookies inherit `Path`, `Domain`, `Secure`, `SameSite` defaults from the session configuration, and `HttpOnly` is on (`docs/cookies.md:86`). No Cargo features named.
- Differs from PHP Laravel:
  - Attributes are builder methods on `Cookie`, lifetimes are spans (`30.days()`) (`docs/cookies.md:62-74`).
  - Cookies attach to the response with `with_cookie`/`without_cookie`, not a `Cookie::queue` facade (`docs/cookies.md:39`, `docs/cookies.md:91`).
- Notes: routes outside `web`, such as `src/routes/api.rs`, send cookies unencrypted (`docs/cookies.md:17`); `EncryptCookies` only encrypts cookies on responses passing back through it, so global middleware cookies are unencrypted (`docs/cookies.md:114-115`); to let JavaScript read a cookie, exclude it from encryption and set `http_only(false)` (`docs/cookies.md:120-135`); a cookie with custom path or domain is deleted only if the removal cookie matches (`docs/cookies.md:101`); excluded cookies are untrusted input (`docs/cookies.md:138-139`).
- See also: requests.md, responses.md, middleware.md, session.md, encryption.md, time.md, testing.md.

## CSRF Protection (`csrf.md`)

URL: https://laravel.com/rust/docs/csrf

- Purpose: `PreventRequestForgery` in the `web` group rejects cross-site state-changing requests.
- Key APIs:
  - `laravel::http::middleware::PreventRequestForgery`: `PreventRequestForgery::new().except(["stripe/*", "webhooks/*"])`, `.allow_same_site()`, used with `middleware.replace(..)` (`docs/csrf.md:93-100`, `docs/csrf.md:118-124`).
  - `.without_middleware::<PreventRequestForgery>()` on a single route (`docs/csrf.md:105-110`).
  - Templates: `{{ csrf_field() }}` renders `<input type="hidden" name="_token" value="...">`; `{{ csrf_token() }}` for a `<meta name="csrf-token">` tag (`docs/csrf.md:52-58`, `docs/csrf.md:67-69`).
  - Headers and cookie: `XSRF-TOKEN` cookie set on `web` responses, clients send `X-XSRF-TOKEN`; fetch clients send `X-CSRF-TOKEN` read from the meta tag (`docs/csrf.md:63`, `docs/csrf.md:67-82`).
- Canonical pattern:
  ```html
  <form method="POST" action="/profile">
      {{ csrf_field() }}

      <!-- Renders <input type="hidden" name="_token" value="..."> -->
  </form>
  ```
  (`docs/csrf.md:52-57`)
- Feature flags / setup: none; `PreventRequestForgery` is in the `web` group by default (`docs/csrf.md:28`).
- Differs from PHP Laravel:
  - Check 1 is the browser's `Sec-Fetch-Site` header (same origin passes); only otherwise is the session token required, answered with `419` (`docs/csrf.md:33-36`).
  - Middleware is named `PreventRequestForgery` and configured by replacing it with `PreventRequestForgery::new().except(..)` (`docs/csrf.md:93-100`).
- Notes: `GET`, `HEAD`, `OPTIONS` are never checked (`docs/csrf.md:28`); older browsers and plain HTTP send no `Sec-Fetch-Site`, so always send the token (`docs/csrf.md:45`); the token changes on login/logout, so read the meta tag at each request (`docs/csrf.md:71`); webhooks are best placed in `src/routes/api.rs`, which CSRF does not cover, and verified by the provider's signature (`docs/csrf.md:87-89`); `allow_same_site` is for subdomain-to-domain posts (`docs/csrf.md:116`); Inertia can handle `419` via expired pages (`docs/csrf.md:40`).
- See also: middleware.md, session.md, templates.md, inertia.md, routing.md.

## Error Handling (`errors.md`)

URL: https://laravel.com/rust/docs/errors

- Purpose: how errors returned from handlers and middleware become responses, and how to report, render and test them.
- Key APIs:
  - `laravel::Result<T>`, `laravel::Error::msg("..")`, `laravel::Error::new(409, BookingConflict)`; any `std::error::Error` and `anyhow::Error` convert with `?` (`docs/errors.md:53`, `docs/errors.md:71-79`, `docs/errors.md:162`).
  - `#[derive(Debug, thiserror::Error, Status)]` with `#[status(409)]` (number or `StatusCode` constant), per variant on enums, default `500`; `laravel::errors::Status` (`docs/errors.md:88-146`).
  - `.context("..")`, `.with_context(|| ..)` via `ErrorContext` (prelude) (`docs/errors.md:168-180`).
  - `laravel::abort!(404)`, `abort!(StatusCode::FORBIDDEN)`, `abort!(409, "The name `{}` is taken.", user.name)`; `or_abort(404)?` (`OrAbort`, prelude); `laravel::abort_if(cond, 403)?`, `laravel::abort_unless(cond, 403)?`; `laravel::abort(429).with_header("retry-after", "60")`; `laravel::abort_with(503, msg)` (`docs/errors.md:189-253`, `docs/errors.md:39`).
  - `laravel::validation::invalid!(email => "..")` returns `InvalidInput` (`docs/errors.md:258-264`).
  - `laravel::report(error)` logs and reports, skips expected (non-5xx) outcomes (`docs/errors.md:290-320`).
  - `Application::configure().with_errors(|errors, config| { .. })` builder: `errors.status::<laravel::db::sqlx::Error>(503)`, `errors.report(|e: &T| ..)`, `errors.report_all(|error| ..)`, `errors.dont_report::<client::Error>()`, `errors.render(|error: &T, request, status| -> Option<Response>)`, `errors.respond(|response, _error, _request| ..)`, `errors.dont_flash([..])` (`docs/errors.md:153-156`, `docs/errors.md:370-379`, `docs/errors.md:387-410`, `docs/errors.md:426-445`, `docs/errors.md:454-456`, `docs/errors.md:467`).
  - Inspecting `laravel::Error`: `status()`, `is::<T>()`, `downcast_ref::<T>()`, `chain()`, `location()` (`docs/errors.md:480-486`).
  - Inertia error page: `impl inertia::Middleware for HandleInertiaRequests { fn error_page(&self) -> Option<&str> }` (`docs/errors.md:356-362`).
  - Testing: `assert_error::<T>()`, `assert_reported::<T>()`, `assert_not_reported`, `assert_nothing_reported()`, `assert_payment_required()`, `client::fake().with(..)`, `client::failed_connection()` (`docs/errors.md:491-522`).
- Canonical pattern:
  ```rust
  pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<User>> {
      let user = User::find_or_fail(id).await?;

      Ok(Json(user))
  }
  ```
  (`docs/errors.md:60-64`)
- Feature flags / setup: `APP_DEBUG=true|false` (`docs/errors.md:37-48`); new applications include `thiserror` (`docs/errors.md:86`). No Cargo features named.
- Differs from PHP Laravel:
  - Errors are Rust types converted by `?`; status via `#[derive(Status)]`, not exception classes (`docs/errors.md:53`, `docs/errors.md:115`).
  - Failures are `5xx` (logged, reported, message hidden) and expected outcomes are non-`5xx` (not reported) (`docs/errors.md:282-285`).
  - Panics are caught and become `500` (`docs/errors.md:325`).
  - Error customization is `with_errors` in `src/app.rs`, with package errors via `app.errors()` in a service provider's `register` (`docs/errors.md:32`, `docs/errors.md:473`).
- Notes: with `APP_DEBUG=false` failure messages become `"Server Error"` except `abort_with` (`docs/errors.md:39`); never leave debug on in production (`docs/errors.md:47-48`); context is hidden from normal responses (`docs/errors.md:184`); can't derive `Status` on a foreign error type, map it with `errors.status` (`docs/errors.md:148`); renderers must set the status or the response is `200` (`docs/errors.md:420`); error views `resources/views/errors/404.html`, fallbacks `errors/4xx.html`, `errors/5xx.html`, receiving `status` and `message` (`docs/errors.md:342-351`); `403` HTML page shows the error message (`docs/errors.md:340`); `JSON` for wants-JSON requests and every `api` route (`docs/errors.md:330`); Laravel never flashes `password`, `password_confirmation`, `current_password` (`docs/errors.md:464`); the app's `with_errors` runs after every service provider (`docs/errors.md:473`).
- See also: logging.md, validation.md, requests.md, routing.md, views.md, inertia.md, head.md, authorization.md, http-client.md, testing.md, prelude.md, packages.md.

## Logging (`logging.md`)

URL: https://laravel.com/rust/docs/logging

- Purpose: structured logging on the `tracing` crate, with channels, levels, JSON or text, and automatic request/command/job context.
- Key APIs:
  - `tracing::trace!`, `debug!`, `info!`, `warn!`, `error!` (`docs/logging.md:143-149`); structured fields `tracing::info!(post.id = post.id, user.id = user.id, "Post published")`, `%` for `Display`, `?` for `Debug` (`docs/logging.md:170`, `docs/logging.md:185`).
  - `laravel::http::RequestId` as a handler argument (`docs/logging.md:205-209`).
  - `laravel::context::add` attaches context to every log line, `add_hidden` keeps it out of logs (`docs/logging.md:226`, `docs/logging.md:232`).
  - Config section `#[config::section] fn logging(env: &Env) -> Logging` with `LogChannel::stderr()`, `LogChannel::daily().level("warn").format(LogFormat::Json)`, `..Logging::from_env(env)` in `src/config/logging.rs` (`docs/logging.md:119-134`).
  - `Application::configure().with_logging(|logging, _| { logging.layer(..) })` (`docs/logging.md:298-303`).
  - Sentry: `sentry::integrations::tracing::layer().with_filter(LevelFilter::ERROR)`, `app.singleton(|_| async { Ok(sentry::init(sentry::ClientOptions::new())) })`, `.booted(|app| async move { app.resolve::<sentry::ClientInitGuard>().await.map(drop) })` (`docs/logging.md:292-308`).
- Canonical pattern:
  ```rust
  tracing::info!(post.id = post.id, user.id = user.id, "Post published");
  ```
  (`docs/logging.md:170`)
- Feature flags / setup: `.env` `LOG_CHANNEL=stderr`, `LOG_LEVEL=info` (`docs/logging.md:32-35`); variables `LOG_LEVEL` or `RUST_LOG`, `LOG_FORMAT` (`text`, `json`), `LOG_CHANNEL` (`stderr`, `stdout`, `daily`), `LOG_DAILY_LEVEL`, `LOG_STDERR_LEVEL`, `LOG_STDOUT_LEVEL`, `LOG_DAILY_DAYS` (`docs/logging.md:39-45`, `docs/logging.md:96-100`); per-module filters `LOG_LEVEL=info,app=debug,sqlx=warn` (`docs/logging.md:55`); declare `mod logging;` in `src/config/mod.rs` (`docs/logging.md:136`); Sentry needs the `sentry` crate (with its `tracing` feature) and `tracing-subscriber` in `Cargo.toml` (`docs/logging.md:290`). Targets table: `laravel::request`, `laravel::console`, `laravel::queue`, `laravel::workflow`, `laravel::http::client`, `laravel::cache`, `laravel::redis`, `laravel::mail`, `laravel::view`, `sqlx::query` (`docs/logging.md:261-272`).
- Differs from PHP Laravel:
  - Messages are written with the `tracing` crate macros, not a `Log` facade; every crate using `tracing` shares channels and format (`docs/logging.md:25`).
  - Channels are `stderr` (default), `stdout`, `daily`; no log files unless `daily` is enabled (`docs/logging.md:30`, `docs/logging.md:96-100`).
  - Request context is a `request` span with `id`, `method`, `path`, `route`; response carries `X-Request-Id` (`docs/logging.md:191`, `docs/logging.md:202`).
- Notes: `RUST_LOG` takes precedence over `LOG_LEVEL` (`docs/logging.md:58`); code-configured channels replace `LOG_CHANNEL` and ignore `LOG_<CHANNEL>_LEVEL`, so set `.level(..)` (`docs/logging.md:136`); without a `%`/`?` prefix, types such as `Timestamp` won't compile as fields (`docs/logging.md:182`); JSON levels are `trace, debug, info, warning, error` (`docs/logging.md:69`); only `5xx` failures are logged as errors, panics log file and line (`docs/logging.md:237`, `docs/logging.md:250`); request lines log at `info` only when `APP_ENV` is `local`, otherwise `debug` (`docs/logging.md:274`); statements over one second log at `warn` (`docs/logging.md:272`); initialize Sentry in a boot hook, not `main`, and Sentry's layer doesn't include request context values (`docs/logging.md:310-312`); long-running commands (`serve`, `schedule:work`, `queue:work`) use a span per request/task/job (`docs/logging.md:221`).
- See also: errors.md, tracing.md, configuration.md, context.md, console.md, scheduling.md, queues.md, packages.md, responses.md, workflows.md, http-client.md, cache.md, redis.md, mail.md, views.md, database.md.

## Tracing (`tracing.md`)

URL: https://laravel.com/rust/docs/tracing

- Purpose: export OpenTelemetry traces (OTLP over HTTP); requests, commands, jobs, queries and more already emit spans.
- Key APIs:
  - `#[tracing::instrument(skip_all, fields(user.id = user.id))]` (`docs/tracing.md:129`); `tracing::Instrument` with `.instrument(tracing::info_span!("popular_posts", user.id = user.id))` (`docs/tracing.md:147-151`).
  - `task::spawn` inherits the active span; `tokio::spawn` does not (`docs/tracing.md:156`).
  - Custom exporter: `logging.tracer_provider(provider)` inside `with_logging`, with `opentelemetry_sdk::trace::SdkTracerProvider::builder().with_batch_exporter(opentelemetry_stdout::SpanExporter::default()).build()` (`docs/tracing.md:177-189`).
- Canonical pattern:
  ```rust
  #[tracing::instrument(skip_all, fields(user.id = user.id))]
  pub async fn popular_posts(user: &User) -> laravel::Result<Vec<Post>> {
      // ...
  }
  ```
  (`docs/tracing.md:129-130`; body elided here, full body at `docs/tracing.md:131-139`)
- Feature flags / setup:
  - Cargo: `laravel-rust = { version = "0.1", features = ["database-postgres", "opentelemetry"] }` (`docs/tracing.md:24-27`).
  - `.env`: `OTEL_SERVICE_NAME`, `OTEL_EXPORTER_OTLP_ENDPOINT` (`docs/tracing.md:31-34`); also `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT`, `OTEL_EXPORTER_OTLP_HEADERS`, `OTEL_EXPORTER_OTLP_TRACES_HEADERS`, `OTEL_RESOURCE_ATTRIBUTES`, `OTEL_SDK_DISABLED` (`docs/tracing.md:44-51`); sampling `OTEL_TRACES_SAMPLER` (`always_on`, `always_off`, `traceidratio`, `parentbased_always_on` default, `parentbased_always_off`, `parentbased_traceidratio`), `OTEL_TRACES_SAMPLER_ARG` (`docs/tracing.md:72-79`).
  - Local Jaeger: `docker run --rm -p 4318:4318 -p 16686:16686 jaegertracing/jaeger` (`docs/tracing.md:38-40`).
  - Custom provider needs `opentelemetry_sdk = "0.33"`, `opentelemetry-stdout = "0.33"` in `Cargo.toml`, same version Laravel uses (`docs/tracing.md:168-173`).
- Differs from PHP Laravel: spans use `tracing` and OpenTelemetry conventions; traces propagate with W3C `traceparent` headers, including from queued jobs and the scheduler (`docs/tracing.md:161-163`).
- Notes: Laravel appends `/v1/traces` to the base endpoint (`docs/tracing.md:46`); `OTEL_SERVICE_NAME` defaults to `APP_NAME` (`docs/tracing.md:49`); default exports every trace (`docs/tracing.md:70`); spans never include bound query parameters, Redis arguments, phone numbers or email contents, and SQL literals become `?` (`docs/tracing.md:108`); request paths, cache keys and messages logged in a span are exported as written, so keep secrets out (`docs/tracing.md:112-113`); spans exported at `debug` and above, so `trace_span!` stays out (`docs/tracing.md:154`); JSON logs include `trace_id` and `span_id` when tracing is enabled (`docs/tracing.md:115`); a custom provider replaces the `OTEL_*` exporter, and exporters needing an active Tokio runtime at init (such as OTLP over gRPC) will panic (`docs/tracing.md:191`); the health route is not traced (`docs/tracing.md:88`).
- See also: logging.md, routing.md, console.md, queues.md, scheduling.md, tasks.md, workflows.md, http-client.md, database.md, cache.md, redis.md, mail.md, sms.md.

# Digging Deeper (1/2)

## Broadcasting (`broadcasting.md`)

URL: https://laravel.com/rust/docs/broadcasting

- Purpose: publish application events to a Reverb server (WebSockets) on public/private/presence channels, with channel authorization, Echo client hooks and a test fake.
- Key APIs:
  - `#[derive(Event)]` + `#[event(broadcast(private = "orders.{order_id}"))]`: broadcast attribute; `public`, `private`, `presence` repeatable, `{field}` placeholders (docs/broadcasting.md:75-87, 108-126).
  - `#[event(broadcast(name = "order.shipped", ...))]`: overrides the default struct-name event name (docs/broadcasting.md:116-121, 130).
  - `#[event(broadcast(public = "orders", immediately))]`: publish without the queue (docs/broadcasting.md:502-512).
  - `#[event(rename = "trackingNumber")]`, `#[event(skip)]` on fields; only `pub` fields (not private/`pub(crate)`) enter the payload and must impl `Serialize` (docs/broadcasting.md:135-152).
  - `#[event(broadcast)]` + `laravel::broadcast::Broadcast` trait: `fn broadcast_on(&self) -> laravel::Result<Vec<Channel>>`, `fn broadcast_with(&self) -> laravel::Result<Value>` (must be a JSON object), `fn broadcast_when(&self) -> bool`; also `broadcast_as` (name) and `broadcast_props` (Inertia) are named (docs/broadcasting.md:159-189).
  - `laravel::broadcast::Channel::private(...)` (docs/broadcasting.md:176).
  - `laravel::broadcast::{Channels, Member}`; `channel.private("orders.{order}", order)`, `channel.presence("teams.{team}", team)`; `Member::new(id, json!(..))?`; callbacks take `Authenticated<User>`, `Auth<User>`, `Inject<T>`, `Params`, models (docs/broadcasting.md:194-228).
  - `broadcast::event(e).to_others()`, `.except_socket(id)`, `.via(name)`, `.on_connection(name)`, `.on_queue(name)` (docs/broadcasting.md:436-477).
  - `broadcast::public(name)`, `broadcast::private(name)`, `broadcast::presence(name)` then `.send(event, payload)` (queued) or `.send_now(..)` (docs/broadcasting.md:484-495).
  - `broadcast::fake()` returning a fake with `assert_broadcasted_where::<E>(|event| ..)` (fields `channels`, `payload`), `assert_broadcasted`, `assert_broadcasted_times`, `assert_not_broadcasted`, `assert_nothing_broadcasted`, `broadcast_named("name")` (docs/broadcasting.md:519-558).
  - JS side: `configureEcho({ broadcaster: 'reverb', namespace: false })`, `useEcho`, `useEchoPublic`, `useEchoPresence`, `useConnectionStatus`, `useSocketId`, `socketId.resolveUsing(() => echo().socketId())` (docs/broadcasting.md:282-288, 299-309, 361-367, 421-431, 456-468).
- Canonical pattern:
  ```rust
  use laravel::event::Event;

  #[derive(Event)]
  #[event(broadcast(private = "orders.{order_id}"))]
  pub struct OrderShipped {
      pub order_id: i64,
      pub tracking_number: String,
      pub(crate) internal_note: String,
  }
  ```
  (docs/broadcasting.md:77-87); dispatched with `OrderShipped { .. }.dispatch().await?;` (docs/broadcasting.md:94-100).
- Feature flags / setup:
  - Cargo feature `reverb`: `laravel-rust = { version = "0.1", features = ["database-postgres", "redis", "sqs", "reverb"] }` (docs/broadcasting.md:41-46).
  - Env: `BROADCAST_CONNECTION` (`reverb`, `log`, `discard`; discard when unset/empty) (docs/broadcasting.md:33-39); `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME` (docs/broadcasting.md:50-58); `BROADCAST_QUEUE_CONNECTION`, `BROADCAST_QUEUE` (docs/broadcasting.md:70); `VITE_REVERB_APP_KEY/HOST/PORT/SCHEME` (docs/broadcasting.md:272-277).
  - Commands: `laravel reverb:start` (docs/broadcasting.md:64-66); `npm install @laravel/echo-react laravel-echo pusher-js` (docs/broadcasting.md:266-268); `npm run build` or `laravel dev` (docs/broadcasting.md:292).
  - Channels registered in `src/routes/channels.rs`, passed by `src/app.rs` to `routing.channels`, served at `POST /broadcasting/auth` (docs/broadcasting.md:194). Echo configured in `resources/js/app.tsx` (docs/broadcasting.md:279).
  - Needs a queue worker plus `laravel reverb:start` alongside `laravel dev` (docs/broadcasting.md:70).
- Differs from PHP Laravel:
  - Channels declared in the `#[event(broadcast(..))]` attribute with `{field}` placeholders instead of a `broadcastOn` method (docs/broadcasting.md:75-81, 108).
  - Payload is the struct's `pub` fields, not an array; `#[event(rename)]`/`#[event(skip)]` shape it (docs/broadcasting.md:135-152).
  - Channel callbacks are async fns using handler-style extractors and model binding by parameter name; `Authenticated<User>` returns `403` for guests (docs/broadcasting.md:194, 210-232).
  - Echo needs `namespace: false` because events do not use the `App.Events` prefix (docs/broadcasting.md:290).
- Notes:
  - Only Reverb is documented as a real connection; `log` and `discard` are the others (docs/broadcasting.md:35-39).
  - Registering a channel does not require auth; a callback returning `true` lets guests subscribe (docs/broadcasting.md:251-252).
  - Echo turns dots in event names into backslashes; prefix with a leading dot, e.g. `'.order.shipped'` (docs/broadcasting.md:130, 353-354).
  - If no socket ID is sent, `to_others` broadcasts to everyone (docs/broadcasting.md:452).
  - Broadcasts go through the queue and retry if Reverb is unreachable; rejected broadcasts fail the job; inside a DB transaction the broadcast waits for commit, `db::transaction` returns publish failures as `AfterCommitError` with `immediately` (docs/broadcasting.md:500-502).
  - One-off broadcasts dispatch no application event, so no listeners run (docs/broadcasting.md:495). An event fake records without broadcasting; use `broadcast::fake()` alone (docs/broadcasting.md:560).
- See also: events.md, queues.md, websockets.md, inertia.md (live props, broadcast-new-values), models.md, handlers.md.

## Cache (`cache.md`)

URL: https://laravel.com/rust/docs/cache

- Purpose: unified cache API over memory, database, Redis, failover and discard stores, with remember/flexible helpers, counters, atomic locks, custom drivers and testing.
- Key APIs:
  - `cache::remember(key, ttl, async || ..)` (docs/cache.md:39, 237); `cache::flexible(key, fresh, total, async || ..)` stale-while-revalidate (docs/cache.md:261).
  - `cache::get`, `cache::has`, `cache::pull`, `cache::many([..])` (docs/cache.md:207-223).
  - `cache::put(key, value, ttl)`, `cache::add` (atomic, returns bool), `cache::put_many`, `cache::touch` (docs/cache.md:281-301).
  - `cache::increment_or_add(key, initial, ttl)`, `cache::increment`, `cache::decrement` (return `Option<i64>`) (docs/cache.md:313, 319-320).
  - `cache::forget`, `cache::flush` (docs/cache.md:331-333).
  - `cache::store("name")?` returns a repository with the same methods; `cache::memo()?` / `.memo()` memoizes reads per request (docs/cache.md:189-194, 356, 362).
  - `cache::lock(name, duration)?` with `.acquire()`, `.release()`, `.get(async || ..)` (returns `Option<T>`), `.block(duration)`, `.owner()`, `.refresh()`, `.refresh_for(d)`, `force_release`; `cache::restore_lock(name, &owner)?`; error `laravel::cache::LockTimeout` checked via `error.is::<LockTimeout>()` (docs/cache.md:378-430, 453, 480, 487, 504, 511).
  - `laravel::cache::tables!();` migration macro (docs/cache.md:78).
  - Config: `laravel::config::cache::{Cache, DatabaseStore}`, `#[config::section]`, `Cache::from_env(env)`, `cache.add_store(name, DatabaseStore::new().connection(..).table(..))`, `StoreConfig::failover([..])`, `StoreConfig::custom("name")` with `.settings(..)` and `definition.settings::<T>()` (docs/cache.md:160-176, 148, 633, 640).
  - Custom driver: trait `laravel::cache::Store` with `get`, `put`, `add`, `increment`, `forget`, `flush`; optional locks `acquire_lock`, `release_lock`, `force_release_lock`, `refresh_lock`, `lock_owner`; optional rate limiting `compare_and_swap` (docs/cache.md:538-614); register via `app.cache().extend("memcached", async |_app, _definition| ..)` in `Application::configure().with_services(..)` (docs/cache.md:620-628).
- Canonical pattern:
  ```rust
  let users: u64 = cache::remember("users:count", 10.minutes(), async || {
      User::query().count().await
  })
  .await?;
  ```
  (docs/cache.md:39-42)
- Feature flags / setup:
  - Env: `CACHE_STORE` (`memory` default when unset, `database`, `redis`, `failover`, `discard`; new apps use `database`) (docs/cache.md:51-64); `CACHE_PREFIX` (docs/cache.md:69); `DB_CACHE_CONNECTION`, `DB_CACHE_TABLE`, `DB_CACHE_LOCK_CONNECTION`, `DB_CACHE_LOCK_TABLE` (docs/cache.md:87); `REDIS_CACHE_CONNECTION`, `REDIS_CACHE_LOCK_CONNECTION` (docs/cache.md:131); `LOG_LEVEL=info,laravel::cache=debug` (docs/cache.md:519).
  - Redis store needs the `redis` Cargo feature (docs/cache.md:125).
  - Commands: `laravel migrate` (docs/cache.md:84), `laravel cache:prune [store]` (docs/cache.md:115-116), `laravel cache:clear [store]` (docs/cache.md:339-340).
  - Custom stores: `src/config/cache.rs` plus `mod cache;` in `src/config/mod.rs` (docs/cache.md:156-182).
- Differs from PHP Laravel:
  - Free functions in `laravel::cache` instead of a facade; typed `Option<T>` reads with serde JSON values (docs/cache.md:189, 207, 286).
  - Every put requires an expiration duration (docs/cache.md:274).
  - `remember`/`flexible` closures are `async ||` returning `laravel::Result` (docs/cache.md:246, 261).
  - Locks are not released on drop or panic (docs/cache.md:436).
- Notes:
  - `memory` store is per process; `cache:clear` cannot clear a running server's memory store (docs/cache.md:343).
  - Flushing ignores `CACHE_PREFIX`; flushing `redis` deletes every key in the connection's DB; flushing `database` empties the whole table (docs/cache.md:134, 346).
  - Cache writes inside a DB transaction on the store's connection roll back with it (docs/cache.md:120).
  - Failover logs a warning, does not copy values between stores, and locks never fail over (docs/cache.md:151).
  - `get` errors on incompatible stored types, while `remember`/`flexible` treat them as a miss (docs/cache.md:286).
  - Concurrent misses each run the `remember` closure; use a lock to serialize (docs/cache.md:248). `flexible` closure may run after the response is sent (docs/cache.md:269).
  - `memory` locks coordinate in one process only; `discard` does not enforce locks (docs/cache.md:367).
  - Acquire the lock before starting a DB transaction (docs/cache.md:433). In spawned tasks use `laravel::task::spawn`, not `tokio::spawn` (docs/cache.md:197).
  - Tests use the `memory` store, isolated per test; expiry testable via time travel (docs/cache.md:645, 661).
- See also: database.md, redis.md, tasks.md, queues.md, logging.md, rate-limiting.md, configuration.md, packages.md, testing.md.

## Concurrency and Tasks (`tasks.md`)

URL: https://laravel.com/rust/docs/tasks

- Purpose: `laravel::task` helpers for concurrent, background, spawned and blocking work that keep application context and tracing span, plus per-process repeating "ticks".
- Key APIs:
  - `task::try_join!(..)` (futures without `.await`, short-circuits on first error) and `task::join!` for non-`Result` operations (docs/tasks.md:24, 33-36, 42).
  - `task::select!` races futures, runs the winning branch, drops the rest (docs/tasks.md:44-54). `join!`/`select!` are re-exports of Tokio's macros (docs/tasks.md:60).
  - `task::map(items, max_concurrent, async |item| ..)` returns results in input order (docs/tasks.md:65, 76-82, 88).
  - `task::timeout(duration, future)` returns nested `Result`, error `task::TimedOut` rendered as `504 Gateway Timeout` (docs/tasks.md:93, 101-105, 111).
  - `task::sleep(500.milliseconds()).await` (docs/tasks.md:135).
  - `task::background(async move { .. Ok(()) })?` returns error only when shutting down (docs/tasks.md:152-159, 165).
  - `task::spawn(future)` returns an awaitable handle (docs/tasks.md:184-187).
  - `task::spawn_blocking(move || ..)` (docs/tasks.md:206-210).
  - Ticks: `Application::configure().with_ticks(|ticks, _| { ticks.every(interval, f).name(..).immediately().jitter(..).run_on_shutdown().when(|host| ..) })` (docs/tasks.md:232-239, 246-252).
  - `laravel::foundation::Host` (`Host::Server`, `Host::Worker { queues, .. }`, `Host::Command`), `host.is_server()`, `host.is_worker()`, `foundation::host()` returning `Option` (docs/tasks.md:262-294).
  - `app.ticks()` in a service provider's `register`; `#[command("feeds:watch", long_running, with_ticks)]` (docs/tasks.md:242, 284).
  - Tests: `app.tick("name").await?` (docs/tasks.md:309).
- Canonical pattern:
  ```rust
  let (users, orders) = task::try_join!(
      db::table("users").count(),
      db::table("orders").count(),
  )?;
  ```
  (docs/tasks.md:33-36)
- Feature flags / setup: `SERVER_SHUTDOWN_TIMEOUT` env bounds waiting for background work on graceful shutdown (docs/tasks.md:167); ticks registered in `src/app.rs` (docs/tasks.md:221). No Cargo features.
- Differs from PHP Laravel:
  - Prefer `laravel::task` over `tokio::spawn` so application context (`resolve`, `config`, HTTP client, logging) propagates (docs/tasks.md:19).
  - Ticks are in-process repeating callbacks in each server and worker, distinct from the fleet-wide scheduler (docs/tasks.md:221, 297).
- Notes:
  - Background work is not retried and is lost on unexpected exit; use a queued job for reliable work (docs/tasks.md:170).
  - Do not read the request or session inside `background`; capture owned values (docs/tasks.md:165).
  - Spawned task errors are not reported automatically; dropping the handle does not cancel the task and shutdown does not wait for it (docs/tasks.md:193-195).
  - `spawn_blocking` closures cannot be cancelled once started, even with `task::timeout` (docs/tasks.md:216).
  - Blocking code inside `join!`/`select!` stalls the other operations (docs/tasks.md:60).
  - Ticks run only in `serve` and `queue:work`, not other commands, the scheduler or tests; each interval starts after the previous tick finishes; `app.tick` ignores `when` (docs/tasks.md:244, 254, 302).
  - Each process runs its ticks independently (docs/tasks.md:297).
- See also: errors.md#reporting-errors, console.md#background-work, console.md#long-running-commands, scheduling.md, queues.md, container.md, configuration.md, packages.md.

## Console (`console.md`)

URL: https://laravel.com/rust/docs/console

- Purpose: write, register, run and test custom console commands, with output, prompts, progress, signal handling and background work.
- Key APIs:
  - `#[command("posts:publish")]` on an `async fn`; params parsed by clap; doc comments become descriptions (docs/console.md:55-80). Extra attrs: `#[command("posts:publish", visible_alias = "publish")]`, `long_running`, `with_ticks` (docs/console.md:137, 656, 668).
  - Injectable params: `&mut Console`, `Inject<T>`, `Section<T>`, `&Application`, excluded from CLI parsing (docs/console.md:87). `#[arg(long)]`, `short`, `default_value_t`, `value_name`, `required` (docs/console.md:92, 101-108).
  - Exit status: return `()`/`Ok(())` = 0, `u8` or `laravel::Result<u8>` for a code; `Err` or panic prints to stderr, reports via error handler, exits 1 (docs/console.md:145, 170).
  - Command structs: `#[derive(clap::Parser)]` + `#[command(name = "..")]` + `#[laravel::console::command] impl X { async fn handle(self, console: &mut Console) }`; register with `Application::configure().with_commands(|commands, _config| { commands.add::<PublishPost>(); })`; `#[laravel::console::command(long_running)]` for structs (docs/console.md:175-219, 666). Import `clap` from `laravel::console` (docs/console.md:140).
  - Output: `console.info/warn/error/step/success` (stderr), `line`, `new_line`, `table(headers, rows)` (stdout), `note(title, text)`, `markup(..)`, `laravel::console::escape_markup` (docs/console.md:231-280). Verbosity: `verbose`, `very_verbose`, `debug`, `is_verbose`, `is_very_verbose`, `is_debug`, `is_quiet` (docs/console.md:299-323).
  - Prompts: `ask`, `password`, `confirm`, with `.required(true)`, `.default(..)`, `.placeholder(..)`, `.validate(|x: &String| ..)`, `.autocomplete(..)`, `.multiline()` (docs/console.md:339-343, 363, 374-385, 456, 463, 478); `choice`, `multiselect`, `.searchable()`, `laravel::console::Choice::new(value, label).hint(..)` (docs/console.md:408-443). Errors `PromptError::Cancelled` (exit 130), `PromptError::NonInteractive` (docs/console.md:366, 484).
  - Progress: `console.progress(total, label)?` with `advance`, `finish`, `cancel`, `fail`, `message`, `hint`; `console.spinner(label)?`; `progress_each(label, items, async |item, mut progress| ..)`; `console.spin(label, async || ..)`; `progress_group` (docs/console.md:510-517, 526-533, 549-554, 566, 572).
  - Signals: `console.trap_shutdown()?` returns `Shutdown` (`is_requested`, `wait`, `Clone`); `console.trap(Signal::Hangup, |_| ..)?`; `laravel::console::Signal` (`Interrupt`, `Terminate`, `Hangup`, `Quit`, `User1`, `User2`) (docs/console.md:588, 610-612, 631-641).
  - `task::background`, `event::dispatch_background` from commands (docs/console.md:673).
  - Tests: `app.command("..")`, `app.command_args([..])`, assertions `assert_successful`, `assert_failed`, `assert_exit_code`, `assert_output_contains`, `assert_error_output_contains`, `assert_output_missing`, `assert_error_output_missing`, `assert_no_output`; `.expects_question`, `.expects_password`, `.expects_confirmation`, `.expects_choice`, `.expects_multiselect`, `.sends_signal(Signal::Interrupt)` (docs/console.md:732-771).
- Canonical pattern:
  ```rust
  /// Publish a draft post.
  #[command("posts:publish")]
  pub async fn publish_post(
      /// The ID of the post to publish.
      id: i64,
      /// Publish the post again if it's already published.
      #[arg(long)]
      force: bool,
      console: &mut Console,
  ) -> laravel::Result<()> {
  ```
  (docs/console.md:54-63; imports `use laravel::console::{Console, command};` at :49)
- Feature flags / setup:
  - Run via `laravel <command>` (e.g. `laravel serve`, `laravel route:list`, `laravel list`, `laravel help route:list`); production `./app migrate --force` (docs/console.md:33-39).
  - Commands live under `src/console/`; `#[command]` functions in the `app` crate are auto-discovered if the module is declared with `mod`; structs registered in `src/app.rs` (docs/console.md:46, 210-212).
  - Global flags `--quiet`/`-q`, `--verbose`/`-v` (up to `-vvv`), `--no-interaction`/`-n` (docs/console.md:288, 484). Env `SERVER_SHUTDOWN_TIMEOUT` (20 s default) (docs/console.md:704).
  - No Cargo features.
- Differs from PHP Laravel:
  - Commands are annotated async functions whose typed params define the input via clap, not a signature string (docs/console.md:46-62).
  - Running the binary with no command starts the HTTP server (docs/console.md:30).
  - Status messages go to stderr, primary output to stdout (docs/console.md:228-238).
  - Same-name registration replaces the previous command (docs/console.md:221).
  - Packages register commands via their service provider (docs/console.md:221).
- Notes:
  - Session and request helpers are unavailable in commands (docs/console.md:41).
  - `validate` is synchronous; load data before the prompt; autocomplete does not restrict input (docs/console.md:400, 473).
  - In non-interactive mode every prompt needs `.default(..)`; `--quiet` does not disable prompts (docs/console.md:484-486).
  - A progress display holds a mutable borrow of `Console`; finish prompts first; progress methods do not change exit status (docs/console.md:533-535). `progress_each` needs a collection of known length (docs/console.md:557).
  - Trapping a signal does not exit or change the exit status (docs/console.md:610).
  - Long-running commands should use `long_running` to avoid a never-closing `command` span; ticks inside use `Host::Command("feeds:watch")` (docs/console.md:646, 668).
  - Tests do not wait for background work; commands run real side effects (e.g. `key:generate` without `--show` edits `.env`); `serve` cannot run in a test; once any answer is scripted all prompts must be scripted (docs/console.md:760, 773-776).
- See also: installation.md#installing-the-laravel-cli, context.md, logging.md, container.md, configuration.md, errors.md#reporting-errors, packages.md#commands, scheduling.md, tasks.md, tracing.md, testing.md.

## Events (`events.md`)

URL: https://laravel.com/rust/docs/events

- Purpose: decouple side effects with event structs and `#[listener]` functions: sync, background, queued, debounced, transaction-aware, plus test fakes.
- Key APIs:
  - `#[derive(Event)]` on a struct, owned fields only (`laravel::event::Event`) (docs/events.md:35-45).
  - `#[listener]` async fn taking `Event<T>` (derefs to the event) then `Inject<T>`/`Section<T>`; returns `()` or `laravel::Result<()>` (docs/events.md:50-71).
  - `app.events().discover(env!("CARGO_CRATE_NAME"))` in a provider's `register(&self, app: &mut Registrar)` (`laravel::container::Registrar`); same call inside `with_events` if the lib crate is not `app` (docs/events.md:81-88).
  - `Application::configure().with_events(|events, _config| { events.listen(async |event: Event<OrderPlaced>| ..) })`; `app.events().listen(..)` in providers; `events.listen_at_dispatch(reserve_stock)` (docs/events.md:95-106, 398).
  - `event.dispatch().await?` (sequential), `event.dispatch_background()?` (no await) (docs/events.md:129-135, 173); `laravel::report(error)` (docs/events.md:156).
  - `#[listener(queued)]` with `#[derive(Event, Queueable)]` (`laravel::queue::Queueable`); extra params `&Attempt` (docs/events.md:184-214).
  - Queue options: `connection`, `queue`, `delay`, `tries`, `backoff`, `timeout`, `name = ".."`, `fail_when_missing_models` (docs/events.md:214, 219-236).
  - Listener structs: `#[listener(queued, ..)] impl X { fn should_queue(&T) -> bool; async fn handle(..); async fn failed(event, &laravel::Error); middleware(&T); debounce_id(&T) }` (docs/events.md:241-286).
  - Debounce: `#[listener(queued, debounce_for = 1.minutes())]`, `max_wait = 5.minutes()`; model event `laravel::model::Updated<User>` with `event.model` (docs/events.md:293-323).
  - Transactions: `db::transaction(async |_| ..)`, `AfterCommitError`, `#[listener(at_dispatch)]`, `#[event(at_dispatch)]` (docs/events.md:342, 371, 376-398).
  - Tests: `event::fake()` returning a fake with `assert_dispatched::<T>()`, `assert_dispatched_where::<T>(|e| ..)`, `assert_dispatched_times::<T>(n)`, `assert_not_dispatched::<T>()`, `assert_not_dispatched_where`, `assert_nothing_dispatched()`, `dispatched::<T>()`, `.only::<T>()`, `.except::<T>()` (docs/events.md:423-458); `app.listener(fn, event).await?` (docs/events.md:477-485); `laravel::event::Queued<L>`, `queue::fake()`, `queue.assert_pushed_where::<Queued<send_receipt>>(..)`, `app.job(Queued::<send_receipt>::new(..)).await.assert_succeeded()` (docs/events.md:501-546).
- Canonical pattern:
  ```rust
  #[derive(Event)]
  pub struct OrderPlaced {
      pub order_id: i64,
      pub email: String,
      pub total: i64,
  }
  ```
  (docs/events.md:37-42) with
  ```rust
  #[listener]
  pub async fn send_receipt(event: Event<OrderPlaced>) -> laravel::Result<()> {
  ```
  (docs/events.md:59-60) and `OrderPlaced { .. }.dispatch().await?;` (docs/events.md:129-135).
- Feature flags / setup: none. Events in `src/events/`, listeners in `src/listeners/` with `pub mod listeners` in `src/lib.rs` (docs/events.md:32, 50, 76). `SERVER_SHUTDOWN_TIMEOUT` bounds waiting for background events (docs/events.md:176).
- Differs from PHP Laravel:
  - Event is a plain struct deriving `Event`; listener is an async function marked `#[listener]`, auto-discovered, no manual registration (docs/events.md:27, 76).
  - Listener options (`queued`, `debounce_for`, `at_dispatch`) live in the attribute rather than interfaces (docs/events.md:184, 305, 385).
- Notes:
  - Do not also pass a `#[listener]` fn to `events.listen`: it runs twice (docs/events.md:108-109).
  - A failing listener skips the remaining ones and `dispatch` returns the error (docs/events.md:146).
  - Background events are in memory only, not retried (docs/events.md:178-179).
  - Inside a DB transaction listeners wait for commit and are discarded on rollback; deferred failures come back as `AfterCommitError`; `at_dispatch` listeners run immediately and should be fast (docs/events.md:160, 330, 371, 396).
  - Queued listener identified by module path; set `name` before renaming/moving with jobs in flight (docs/events.md:236). Deleted model rows delete the job unless `fail_when_missing_models` (docs/events.md:214).
  - Debounced jobs tracked in the default cache store; use a shared store for multiple servers (docs/events.md:325).
  - `event::fake()` stops listeners, so nothing reaches the queue; use `queue::fake()` alone for queued listeners (docs/events.md:535). In tests `app.listener` runs queued listeners on the `sync` connection (docs/events.md:493).
- See also: models.md#events, broadcasting.md, mail.md, container.md, configuration.md, errors.md, queues.md, database.md#transactions, cache.md, testing.md#swapping-services.

## Feature Flags (`feature-flags.md`)

URL: https://laravel.com/rust/docs/feature-flags

- Purpose: define `#[flag]` functions that resolve a per-scope value once (user, team, guest, application), persist it, and check/update/purge it.
- Key APIs:
  - `#[flag]` / `#[flag(name = "new_api")]` on a fn (`laravel::feature::flag`); generates a unit struct named like the fn; may be `async`, return `laravel::Result`, take `Inject<T>`/`Section<T>` after the scope (docs/feature-flags.md:80-100, 112-118, 131, 144).
  - Scope param: `&User`, `&Team`, `Option<&User>` (guests), none (application-wide) (docs/feature-flags.md:90, 245, 271, 307).
  - Rich values: return `Option<T>` where `T: Serialize + Deserialize + Clone` (docs/feature-flags.md:149, 166).
  - `HasFeatures` trait (prelude), `fn feature_key(&self) -> ScopeKey`, `ScopeKey::new("Team", self.id)` (`laravel::feature::{HasFeatures, ScopeKey}`) (docs/feature-flags.md:180, 223-231).
  - Checks: `user.features().active(features::new_api).await?`, `.value(..)`, `.all()` (JSON object by stored name), `.find(name)` (docs/feature-flags.md:194, 205, 356, 374, 582).
  - Application-wide: `feature::active(..)`, `feature::deactivate(..)`; guests: `feature::guest::<User>()` (docs/feature-flags.md:296, 312-317, 445).
  - `RequireFeature::new(features::new_api)` middleware (400 when inactive), `.otherwise(async || Redirect::to("/upgrade"))` (docs/feature-flags.md:325-348).
  - `ShareFeatures::<User>::new()` appended in `middleware.web(|web| ..)`; template function `feature(name)` (docs/feature-flags.md:383-405). Inertia: `inertia::Middleware::share` returning `props! { features => features }` (docs/feature-flags.md:371-380).
  - `feature::load(features::billing_v2, &teams).await?` eager load (docs/feature-flags.md:418).
  - Updates: `activate`, `activate_with`, `deactivate`, `forget`; `feature::everyone().activate(..)`/`.activate_with(..)` (docs/feature-flags.md:435-442, 457-461).
  - By name: `feature::find(&name)` returns `Option<AnyFlag>`, `feature::defined()` (docs/feature-flags.md:484, 507, 518).
  - Custom store: trait `laravel::feature::FeatureStore` with `get_many`, `add`, `set`, `update_all`, `forget`, `purge`, `stored_names`; optional `defined_for`; types `StoredValues`, `ScopeKey`; register `app.features().extend("redis", |_app| async { Ok(RedisFeatureStore) })` (docs/feature-flags.md:526-592).
  - Tests: `feature::fake(flag, value)`, `feature::fake_using(flag, |user| ..)`, `Lottery::always_win()`, `Lottery::always_lose()` (docs/feature-flags.md:611-624).
- Canonical pattern:
  ```rust
  #[flag]
  pub fn new_api(user: &User) -> bool {
      user.is_staff || Lottery::odds(1, 100).draw()
  }
  ```
  (docs/feature-flags.md:89-92), checked with `user.features().active(features::new_api).await?` (docs/feature-flags.md:194).
- Feature flags / setup:
  - Env: `FEATURE_STORE` (default `database`; `memory` or custom name), `DB_FEATURE_CONNECTION`, `DB_FEATURE_TABLE` (default `features`) (docs/feature-flags.md:37-41). `memory` is used automatically when no database is configured (docs/feature-flags.md:43).
  - Migration `laravel::feature::table!();` (not created by default), or hand-written `schema().create("features", ..)` with unique `["name", "scope"]` (docs/feature-flags.md:48-75).
  - Command: `laravel feature:purge [names] [--except ..] [--except-defined]` (docs/feature-flags.md:472-478).
  - Flags organized in `src/features.rs` (docs/feature-flags.md:80). No Cargo features named.
- Differs from PHP Laravel:
  - Flags are `#[flag]` functions; each generates a unit struct passed at check time, so a misspelled feature fails to compile (docs/feature-flags.md:97).
  - Flags are typed to their scope; a team flag checked on a `User` does not compile (docs/feature-flags.md:258).
  - Rich values are `Option<T>` (serde), not arbitrary mixed values (docs/feature-flags.md:149).
  - Guests: `&User` flags are inactive for guests without running; `Option<&User>` opts in (docs/feature-flags.md:263).
  - Resolved value stored on first check and reused (docs/feature-flags.md:30, 95).
- Notes:
  - `let new_api = user.features().active(new_api)` does not compile; reference `features::new_api` (docs/feature-flags.md:100).
  - A flag returning an error stores nothing and re-runs next check; undeserializable stored values are recomputed (docs/feature-flags.md:142, 175).
  - Renaming a function orphans stored rows; keep `name`; changing a scope kind orphans values (docs/feature-flags.md:105, 234).
  - Keep the unique index on `name` and `scope` (docs/feature-flags.md:75). `add` in a custom store must be atomic (docs/feature-flags.md:582).
  - `activate`/`activate_with`/`deactivate` on `everyone()` only modify stored entries; update the flag fn when finalizing (docs/feature-flags.md:464).
  - `RequireFeature` supports user and application-wide features only; team scopes need custom middleware (docs/feature-flags.md:351).
  - Hiding UI does not protect the route (docs/feature-flags.md:407-408). Undefined name in `feature(name)` fails template rendering (docs/feature-flags.md:395).
  - Invalid JSON for `AnyFlag` returns `422` without modifying the store (docs/feature-flags.md:518).
  - Prefer `feature::fake` over `Lottery::fix` in HTTP tests (docs/feature-flags.md:624).
- See also: migrations.md#framework-tables, lottery.md, container.md#in-handlers, configuration.md, middleware.md, inertia.md#shared-data, templates.md, authorization.md, packages.md#service-providers.

## File Storage (`filesystem.md`)

URL: https://laravel.com/rust/docs/filesystem

- Purpose: `laravel::storage` unified API over local disks, Laravel Cloud Object Storage and S3-compatible stores.
- Key APIs:
  - Top-level fns on the default disk: `storage::put`, `get`, `json`, `get_with_limit`, `read_stream`, `exists`, `missing`, `delete`, `size`, `last_modified`, `mime_type`, `metadata`, `copy`, `move_to`, `files`, `all_files`, `directories`, `all_directories`, `make_directory`, `delete_directory` (docs/filesystem.md:187, 234-250, 258, 343-347, 402, 479-493). `storage::disk("s3")?` returns a handle with the same methods (docs/filesystem.md:196).
  - `storage::build(LocalDisk::new("/var/imports"))?` on-demand disk (docs/filesystem.md:212).
  - `storage::download(path)?.name("Invoice.pdf")` returning `laravel::storage::FileResponse`; `storage::response` for inline (docs/filesystem.md:280-294).
  - `disk.url(path).await?`, `storage::temporary_url(path, 5.minutes())`, `storage::temporary_upload_url(path, ttl)` returning `url`, `method`, `headers` (docs/filesystem.md:308, 322, 330-332).
  - `write_stream(path, chunks)`; `read_stream` returns a value whose `stream` field yields bytes (docs/filesystem.md:248-250, 388, 392).
  - `copy_to_disk`, `move_to_disk`, `copy_to_disk_as`, `move_to_disk_as` (docs/filesystem.md:397, 407-409).
  - Uploads: `UploadedFile` (`laravel::http::UploadedFile`) `.store(dir).disk("public").await?`, `.store_as(dir, name)`, `.extension()` (docs/filesystem.md:420-431, 450-455).
  - Errors: `storage::InvalidPath`, `storage::TooLarge` (8 MiB), `storage::NotFound` (docs/filesystem.md:201, 239, 263). `laravel::storage::Bytes` (docs/filesystem.md:267).
  - Config types in `laravel::config::filesystems`: `Filesystems::from_env`, `add_disk`, `LocalDisk::new(..).mount("/images").public()`, `LaravelCloudDisk::new(bucket, endpoint, key, secret).public_url(..)`, `S3Disk::new(bucket, region).credentials(..).endpoint(..).path_style().public_url(..)`, `ReadThroughDisk::new("s3", "local")` with `.throw_on_promotion_failure()`, `.without_promotion()` (docs/filesystem.md:44-51, 71-79, 99-110, 147-159, 168-173).
  - Tests: `storage::fake("public")?` returning a fake with `assert_exists`, `assert_missing`, `assert_contents` (docs/filesystem.md:511, 526, 532).
- Canonical pattern:
  ```rust
  storage::put("reports/monthly.csv", "name,total\nTaylor,42\n").await?;
  ```
  (docs/filesystem.md:187), and for a specific disk:
  ```rust
  storage::disk("s3")?
      .put("reports/monthly.csv", "name,total\nTaylor,42\n")
      .await?;
  ```
  (docs/filesystem.md:196-198)
- Feature flags / setup:
  - Cargo feature `s3`: `laravel-rust = { version = "0.1", features = ["s3"] }` (docs/filesystem.md:116-121). Laravel Cloud Object Storage needs no extra feature or AWS SDK dependency (docs/filesystem.md:89).
  - Env: `FILESYSTEM_DISK` (docs/filesystem.md:32); `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_DEFAULT_REGION`, `AWS_BUCKET`, `AWS_ENDPOINT`, `AWS_USE_PATH_STYLE_ENDPOINT`, `AWS_URL` (docs/filesystem.md:125-140); `APP_KEY` signs local temporary URLs (docs/filesystem.md:325); example `CLOUD_BUCKET_ENDPOINT/KEY/SECRET` (docs/filesystem.md:105-107).
  - Built-in disks: `local` (`storage/app/private`, default), `public` (`storage/app/public`, served at `/storage`), `s3` (docs/filesystem.md:34-38, 66). Extra disks in `src/config/filesystems.rs` plus `mod filesystems;` in `src/config/mod.rs` (docs/filesystem.md:40-61).
- Differs from PHP Laravel:
  - Free functions in `laravel::storage`, disks fetched with `storage::disk(name)?` instead of a facade (docs/filesystem.md:180-196).
  - Disks configured in Rust (`LocalDisk`, `S3Disk`, ...) rather than a config array (docs/filesystem.md:40-55).
  - Laravel Cloud buckets register themselves automatically and replace same-named built-in disks (docs/filesystem.md:91).
  - Missing-file reads return `storage::NotFound` (500 if returned directly); `download`/`response` return 404 (docs/filesystem.md:263, 280).
- Notes:
  - `get`/`json` reject files over 8 MiB; `put` holds the file in memory (docs/filesystem.md:239, 377).
  - Paths starting with `/` or containing `..` are rejected (docs/filesystem.md:201).
  - On-demand local disks cannot generate URLs (docs/filesystem.md:217).
  - Laravel never alters object ACLs, so a public URL for a private bucket does not expose the file (docs/filesystem.md:142). Private Cloud bucket temporary URLs valid up to seven days (docs/filesystem.md:93).
  - Do not rely on `mime_type` for security validation (docs/filesystem.md:354). Never pass `client_name` to `store_as` (docs/filesystem.md:463).
  - Cross-disk move copies first, deletes only on success; deleting from a read-through disk removes from both; deleting a missing path succeeds (docs/filesystem.md:175, 412, 468).
  - A route matching a disk mount path takes precedence (docs/filesystem.md:84).
- See also: configuration.md#config-files, http-client.md, validation.md#files, requests.md#files, testing.md#making-requests.

## HTTP Client (`http-client.md`)

URL: https://laravel.com/rust/docs/http-client

- Purpose: reqwest-based outgoing HTTP client in `laravel::http::client` with retries, timeouts, streaming/SSE, shared or dedicated clients, and a request fake.
- Key APIs:
  - `client::get/post/put/patch/delete/head(url)` awaited directly; `.send()` yields the future without awaiting (docs/http-client.md:40-45, 465-474).
  - `Response`: `status()`, `successful()`, `redirect()`, `failed()`, `client_error()`, `server_error()`, `header(..)`, `headers()`, `url()`, `bytes()`, `text()`, `json::<T>()`, `ensure_successful()` (docs/http-client.md:57-68, 423).
  - Request builder: `.json(..)`, `.query(..)`, `.form(..)`, `.body(text, content_type)`, `.body_file(path, content_type)`, `.attach(name, Attachment)`, `.header`, `.headers`, `.accept`, `.accept_json`, `.token`, `.basic_auth`, `.url_parameters(..)` with `{name}` / `{+name}`, `.timeout`, `.total_timeout`, `.retry(n, delay|Backoff::exponential(d))`, `.retry_when(|error, attempt| ..)`, `.ensure_successful()`, `.stream()`, `.configure_transport(..)` (docs/http-client.md:102-104, 115-135, 143-153, 165, 212-224, 237-247, 334-339, 350, 367-371, 388, 402, 418, 507, 648).
  - `laravel::http::client::Attachment`: `from_path`, `from_data(bytes, name)`, `.named(..)`, `.mime(..)`; `&UploadedFile` is attachable (docs/http-client.md:165-176, 193).
  - `client::base_url(..)` returns `PendingRequest` template (docs/http-client.md:298, 305).
  - Errors `client::Error`: `Connection` (`error.is_timeout()`), `Status` (`error.response()`), `Decode`, `Invalid` (docs/http-client.md:353, 425-432, 446-452).
  - Streaming: `StreamedResponse` with `chunks()`, `events()` (SSE, `data()`, `json()`), `into_response()`; `laravel::http::sse::EventStream::channel(async move |sender| ..)` (docs/http-client.md:497-532, 539, 546, 565).
  - Shared client: `laravel::http::client::Client::new().timeout(..).connect_timeout(..).user_agent(..).before_sending(|request| ..).after_response(|response| ..)` registered via `app.instance(..)` in `.with_services` (docs/http-client.md:596-615); `Client::configure_transport`, `laravel::http::client::reqwest` (docs/http-client.md:643-650).
  - Fake: `client::fake()` with `.with(pattern, response|callback)`, `client::response().status(..).json(..).header(..).body(..)`, `client::failed_connection()`, `client::sequence().push(..).when_empty(..)`, `.prevent_stray_requests()`, `.allow_stray_requests([..])`; assertions `assert_sent`, `assert_not_sent`, `assert_sent_count`, `assert_nothing_sent`, `sent()`, `recorded()`; `Request` methods `method`, `url`, `header`, `has_header`, `headers`, `body`, `data`, `json::<T>()`, `files`, `has_file` (docs/http-client.md:739-777, 789-808, 819-825, 868-929).
- Canonical pattern:
  ```rust
  let user: serde_json::Value = client::get("https://api.github.com/users/taylorotwell")
      .ensure_successful()
      .await?
      .json()?;
  ```
  (docs/http-client.md:417-420); import `use laravel::http::client;` (docs/http-client.md:43).
- Feature flags / setup:
  - none required. Defaults: `timeout` 30 s, `connect_timeout` 10 s, `user_agent` `Laravel-Rust/<version>` (docs/http-client.md:344, 590-594).
  - Logging: `LOG_LEVEL=info,laravel::http::client=debug` (docs/http-client.md:721).
  - Secrets via `#[derive(Clone, Section)]` with `#[env("GITHUB_TOKEN", required)]` in `src/config/services.rs` (docs/http-client.md:264-271).
- Differs from PHP Laravel:
  - Free functions in `laravel::http::client` instead of an `Http` facade; awaiting sends the request (docs/http-client.md:35, 45).
  - 4xx/5xx return `Ok(response)` until `ensure_successful` is called (docs/http-client.md:48, 412).
  - `json()`/`text()` are synchronous; body is already buffered (docs/http-client.md:70).
  - Typed `client::Error` enum with four variants (docs/http-client.md:425-432).
  - `url_parameters` percent-encodes path segments instead of `format!` interpolation (docs/http-client.md:329).
- Notes:
  - Retries resend the same request; only retry idempotent operations (docs/http-client.md:406-407). `Retry-After` on `429`/`503` honored only within the timeout / `total_timeout` budget (docs/http-client.md:377).
  - Forward `UploadedFile` inside the handler, not in a queued job or background task (docs/http-client.md:200). Inside self-spawned tasks use `laravel::task::spawn` (docs/http-client.md:50).
  - Streaming timeouts apply per chunk (docs/http-client.md:534). `Authorization`, `Proxy-Authorization`, `Cookie` values are redacted (docs/http-client.md:289); credentials and query strings are stripped from logs (docs/http-client.md:721).
  - Use `app.instance` (not lazy `singleton`) for the shared client; avoid creating a dedicated `Client` per request (docs/http-client.md:617, 660). Per-request `configure_transport` creates an isolated pool (docs/http-client.md:653).
  - Fake: keep the handle alive; third-party SDKs with their own HTTP client bypass it; hooks and retries still run without sleeping; unmatched requests get empty `200` unless stray requests are prevented; an exhausted sequence fails with `Error::Invalid` unless `when_empty` is set (docs/http-client.md:747, 775-778, 798, 912).
- See also: tasks.md#spawned-tasks, tasks.md#concurrent-operations, requests.md#keeping-uploaded-files, configuration.md#your-own-config-sections, errors.md, responses.md#event-streams, filesystem.md#streaming-large-files, container.md, tracing.md#traces-across-services.

# Digging Deeper (2/2)

## Package Development (`packages.md`)

URL: https://laravel.com/rust/docs/packages

- Purpose: build reusable library crates that depend on `laravel-rust` and plug into an app through a service provider (config, services, routes, views, assets, migrations, commands, errors, logging).
- Key APIs:
  - `laravel::foundation::ServiceProvider` trait with optional `fn config(&self, config: &mut Config, env: &Env)`, `fn register(&self, app: &mut Registrar)`, `async fn boot(&self, app: &Container) -> laravel::Result<()>`; order config, register, boot (docs/packages.md:54-86).
  - `Registrar` builders: `routing()`, `middleware()`, `views()`, `events()`, `commands()`, `schedule()`, `ticks()`, `errors()`, `logging()`, `head()`, `migrations()`, `sessions()`/`cache()`/`mail()`/`queue()`/`features()` (docs/packages.md:93-106); packages cannot register auth guards (docs/packages.md:108).
  - `Application::configure().with_providers(|providers| { providers.add(..) })` registers a provider in the app (docs/packages.md:156-163).
  - `#[derive(Debug, Clone, Section)]` with `#[env("INSPIRE_HEADER", default = true)]` / `#[env("INSPIRE_QUOTES", separator = "|")]` for config (docs/packages.md:172-182); `config.discover(env!("CARGO_CRATE_NAME"), env)` (docs/packages.md:192); `config.set(..)` (docs/packages.md:197); `config.section_mut::<T>()` in the app's `with_config` (docs/packages.md:208).
  - `app.singleton(async |app| { .. })` (docs/packages.md:236); `#[singleton]` / `#[bind]` plus `app.discover(env!("CARGO_CRATE_NAME"))` (docs/packages.md:246-259); `Inject<T>` (docs/packages.md:262).
  - `app.routing().web(|route| ..)` (docs/packages.md:273); `app.routing().assets("inspire", laravel::embed!("public"))` served under `/vendor/<namespace>/<path>` (docs/packages.md:334-340); `vendor_asset("inspire", "inspire.css")` (docs/packages.md:347).
  - `app.middleware().web(|web| web.append(..))`; app can `web.remove::<AddInspiration>()` (docs/packages.md:298-306).
  - `app.views().namespace("inspire", laravel::embed!("resources/views"))`; render with `view("inspire::quote", data! { quote })` (docs/packages.md:317-321).
  - `app.migrations().add(laravel::db::migrations!("database/migrations"))` (docs/packages.md:419).
  - `#[command("inspire:list")]` with `Console`, `console.line(..)` (docs/packages.md:442-447); `app.schedule().command("billing:sync-invoices").daily_at("08:00")` (docs/packages.md:460-462); `app.commands()` registers command structs (docs/packages.md:99).
  - `#[derive(Debug, thiserror::Error, Status)]` with `#[status(402)]` (docs/packages.md:477-480); `app.errors()`: `dont_report::<T>()`, `dont_flash([..])`, `render(|error: &T, request, status| ..)` (docs/packages.md:493-498).
  - `app.logging().layer(telemetry_layer())` (docs/packages.md:526).
  - `laravel::abort_with(500, msg)` to fail `boot` (docs/packages.md:554).
  - Testing: `for_testing(env!("CARGO_MANIFEST_DIR"))`, `ApplicationBuilder`, `#[laravel::test(app = create)]`, `.with_envs(..)`, `.refresh_database()`, `.create().boot().await` (docs/packages.md:587-599, 615, 672-688).
- Canonical pattern:
  ```rust
  use laravel::config::{Config, Env};
  use laravel::container::{Container, Registrar};
  use laravel::foundation::ServiceProvider;

  pub struct InspireServiceProvider;

  impl ServiceProvider for InspireServiceProvider {
      fn config(&self, config: &mut Config, env: &Env) {
          // Register your package's default configuration...
      }

      fn register(&self, app: &mut Registrar) {
          // Register services, routes, views, commands, and more...
      }

      async fn boot(&self, app: &Container) -> laravel::Result<()> {
          // Validate configuration or run startup checks...

          Ok(())
      }
  }
  ```
  (docs/packages.md:56-78)
- Feature flags / setup:
  - `cargo add laravel-rust --no-default-features` in the package, since default features would force Inertia and MiniJinja on every consumer (docs/packages.md:40-43); `laravel-rust = { version = "0.1", default-features = false, features = ["database"] }` (docs/packages.md:48).
  - Install: `cargo add example-package`, optionally `--features pdf`, `cargo add --path ../example-package`; then `providers.add(..)` in `src/app.rs` (docs/packages.md:121, 131, 139, 161).
  - Dev-dependency `minijinja` feature for testing `.html` views: `cargo add --dev laravel-rust --no-default-features --features minijinja` (docs/packages.md:326, 576).
  - `build.rs` with `println!("cargo::rerun-if-changed=database/migrations");` for new migration files (docs/packages.md:427-429).
  - Vite assets: `npx vite build`, `cargo package --list`, `include = [.., "dist/**", ..]` in `Cargo.toml` (docs/packages.md:399-408).
- Differs from PHP Laravel:
  - Providers are registered explicitly in `src/app.rs`, no auto-discovery (docs/packages.md:113, 154-163).
  - Templates and assets are embedded with `laravel::embed!` because the app deploys as a single binary (docs/packages.md:311, 334); the app overrides views via `resources/views/vendor/inspire/quote.html` and assets via `public/vendor/inspire/` (docs/packages.md:321, 350).
  - Config is a typed `#[derive(Section)]` struct; the app overrides fields with `config.section_mut::<T>()` (docs/packages.md:172-210).
  - `register` cannot resolve services; they are lazy singleton factories (docs/packages.md:86, 244).
  - Packages cannot register authentication guards (docs/packages.md:108).
  - Route handlers must be `pub` so apps link to them by handler path (docs/packages.md:284).
- Notes:
  - Later providers override earlier ones for the same service or setting (docs/packages.md:165).
  - The app's `with_middleware` and `with_errors` callbacks run after all providers, so app settings win (docs/packages.md:306, 514).
  - Debug builds read embedded files from disk; adding a new file needs a rebuild (docs/packages.md:329).
  - Returning an error from `boot` stops app startup and names the provider (docs/packages.md:536, 564).
  - Cargo does not detect new migration files without `build.rs` (docs/packages.md:423).
- See also: configuration.md, container.md, routing.md, middleware.md, events.md, console.md, scheduling.md, errors.md, logging.md, migrations.md, urls.md, testing.md.

## Processes (`processes.md`)

URL: https://laravel.com/rust/docs/processes

- Purpose: run external programs from the app (`laravel::process`) with captured output, timeouts, streaming, signals, and test fakes.
- Key APIs:
  - `process::run([..]).await?` returns `ProcessResult`; args are passed directly, no shell (docs/processes.md:32-38).
  - `ProcessResult`: `command()`, `successful()`, `failed()`, `exit_code()` (`Option`), `output()`, `error_output()`, `see_in_output(..)`, `see_in_error_output(..)`, `output_bytes()`, `error_output_bytes()`, `ensure_successful()` (docs/processes.md:44-57, 67).
  - Errors `ProcessFailed` (non-zero via `ensure_successful`, becomes 500) and `ProcessTimedOut` with `result()` and `is_idle()` (docs/processes.md:62-72, 174); `error.downcast_ref::<ProcessTimedOut>()` / `io::Error` (docs/processes.md:84-93).
  - `Process::shell("..")` (`sh -c` / `cmd /C`) (docs/processes.md:109-114); `Process::new([..])` builder (docs/processes.md:131).
  - Builder: `.path(..)`, `.timeout(..)`, `.forever()`, `.idle_timeout(..)`, `.env(k, v)`, `.envs([..])`, `.remove_env(..)`, `.without_inheriting_env()`, `.input(..)`, `.on_output(|output| ..)` with `OutputKind::Stdout/Stderr`, `output.text()`, `.quietly()` (docs/processes.md:131-247).
  - `.start()?` returns `RunningProcess`: `wait()`, `id()`, `running()`, `chunks()` (once only; `laravel::stream::StreamExt`), `wait_until(|output| ..)` returning bool, `stop(grace_period)`, `signal(Signal::User2)` on Unix (docs/processes.md:252-333).
  - Concurrency with `task::try_join!` (docs/processes.md:346).
  - Testing: `process::fake()`, `.with(pattern, result)`, `process::result()` with `.output()`, `.error_output()`, `.exit_code()`, `.timed_out()`, `.failed_to_start(kind)`; `process::sequence([..])`; `.prevent_stray_processes()`; `Invocation` (`command`, `program`, `arguments`, `path`, `timeout`, `env`, `input`); assertions `assert_ran`, `assert_ran_times`, `assert_not_ran`, `assert_ran_in_order`, `assert_ran_where`, `assert_nothing_ran` (docs/processes.md:365-476).
- Canonical pattern:
  ```rust
  use laravel::process;

  pub async fn show() -> laravel::Result<String> {
      let result = process::run(["git", "log", "-1", "--format=%h %s"]).await?;

      Ok(result.output().into_owned())
  }
  ```
  (docs/processes.md:35-41)
- Feature flags / setup: none.
- Differs from PHP Laravel:
  - A non-zero exit returns `Ok(result)`; failure needs an explicit `ensure_successful()?` (docs/processes.md:62-67).
  - Arrays run without a shell; shell features need `Process::shell` (docs/processes.md:32, 109).
  - Dropping a `RunningProcess` or cancelling the in-flight future terminates the child and, on Unix, its process group (docs/processes.md:335).
  - Failures are typed errors (`ProcessTimedOut`, `ProcessFailed`, `io::Error`) matched via `downcast_ref` / `is::<T>()` (docs/processes.md:70-93).
- Notes:
  - Default timeout 60 seconds (docs/processes.md:161).
  - Never interpolate untrusted input into `Process::shell` (docs/processes.md:119-120).
  - `without_inheriting_env()` stops secrets such as `APP_KEY` leaking to untrusted programs (docs/processes.md:192).
  - Processes run in the app base path by default (docs/processes.md:142).
  - Output chunks may span partial lines; keep `wait_until` patterns short (docs/processes.md:234, 307).
  - `stop` on Windows terminates immediately; `signal` is Unix only (docs/processes.md:312, 327).
  - An exhausted `process::sequence` errors on further matches; faked output streams one line at a time (docs/processes.md:405).
  - Keep the fake handle alive; dropping it restores real execution (docs/processes.md:373).
- See also: console.md, tasks.md, testing.md, configuration.md.

## Queues (`queues.md`)

URL: https://laravel.com/rust/docs/queues

- Purpose: defer work as `Queueable` jobs on database, Redis, SQS or Laravel Cloud queues, with retries, middleware, chains, batches, workers, failed-job tooling and fakes.
- Key APIs:
  - `#[derive(Queueable)]` struct plus `#[job]` impl with `async fn handle(self) -> laravel::Result<()>`; `handle` may take `Inject<T>`, `Section<T>`, `&Attempt` (docs/queues.md:331-361). Jobs are auto-discovered (docs/queues.md:321).
  - `#[job(..)]` options: `queue`, `tries`, `backoff`, `timeout`, `retry_for`, `max_errors`, `debounce_for`, `max_wait`, `name`, `fail_when_missing_models` (docs/queues.md:606-616). `fn debounce_id(&self)` (docs/queues.md:562). `async fn failed(self, error: &laravel::Error)` (docs/queues.md:712).
  - Dispatch: `Job { .. }.dispatch().await?` returns `JobId`; modifiers `.on_connection()`, `.on_queue()`, `.delay()`, `.on_group()`, `.deduplication_id()` (docs/queues.md:477-482, 250-254, 263-267); `dispatch_sync()` (docs/queues.md:518); `queue::bulk(jobs)` (docs/queues.md:541).
  - `Attempt`: `number()`, `id()`, `name()`, `connection()`, `queue()`, `release(delay)`, `delete()`, `fail(error)`, `prepend_to_chain(..)`, `append_to_chain(..)`, `add_to_batch(..)`, `cancel_batch()` (docs/queues.md:641-691, 914-920, 1123-1130).
  - Job middleware: `#[middleware]` from `laravel::queue` with `Next`, `next.run().await`; `fn middleware(&self) -> impl IntoMiddleware`; `MiddlewareGroup::new().with(..)` (docs/queues.md:738-743, 798, 828-829).
  - Chains: `queue::chain((..))`, `.then(..)`, `.catch(..)`, `.on_connection()`, `.on_queue()`, `.delay()` (docs/queues.md:860-894, 939). Callbacks: `#[callback]` impl with `catch`, `then`, `finally`, or an async function (docs/queues.md:956-962, 1012-1016, 1058-1059).
  - Batches: `queue::batch(..)` with `.name()`, `.then()`, `.catch()`, `.finally()`, `.allow_failures()`, returns `BatchId`; `queue::find_batch(id)`, `queue::cancel_batch(id)`; `Batch` has `progress`, `total_jobs`, `pending_jobs`, `failed_jobs`, `is_finished`, `is_cancelled` (docs/queues.md:984-992, 1135-1148, 1156).
  - Config: `Queue::from_env(env)`, `queue.add_connection(..)`, `DatabaseQueue::new().connection().table().queue()`, `RedisQueue::from_env(env).block_for(5.seconds())`, `queue.failed = FailedJobs::Discard`, `ConnectionConfig::custom("..").queue(..).settings(..)` (docs/queues.md:187, 209, 296-307, 1637-1642). `laravel::queue::tables!()` macro (docs/queues.md:114).
  - Ops: `queue::manager().sizes(connection, queue)` with `pending`, `delayed`, `reserved`, `total()` (docs/queues.md:1311-1321).
  - Events in `laravel::queue::events`: `JobProcessed` (outcomes `Succeeded`, `Released`, `Deleted`, `Debounced`, `MissingModels`, `Retrying`, `Failed`), `JobFailed`, `JobInfo`; errors `JobTimedOut`, `MissingModels`, `TooManyAttempts` (docs/queues.md:1360-1421).
  - Custom driver: traits `Driver` and `ReservedJob`, `LEASE`, `Reservation::{Held, Lost}`, `app.queue().extend("cloudflare", async |_app, definition| ..)` (docs/queues.md:1436, 1497-1608, 1611, 1621).
  - Testing: `queue::fake()` with `.only::<T>()`, `.except::<T>()`, `assert_pushed`, `assert_pushed_times`, `assert_pushed_where`, `assert_chained`, `assert_batched`, `assert_nothing_batched`; `app.job(..)` with `assert_succeeded`, `assert_released`, `assert_released_after`, `assert_deleted`, `assert_failed`, `assert_failed_with::<E>()`, `attempt(n)`, `.in_batch()`, `added_to_batch()`, `assert_batch_cancelled()`; `app.callback(..).total_jobs(3).then()` (docs/queues.md:1659-1790).
- Canonical pattern:
  ```rust
  // src/jobs/process_podcast.rs
  use laravel::queue::{Queueable, job};

  use crate::models::Podcast;

  #[derive(Queueable)]
  pub struct ProcessPodcast {
      pub podcast_id: i64,
  }

  #[job]
  impl ProcessPodcast {
      async fn handle(self) -> laravel::Result<()> {
          let podcast = Podcast::find_or_fail(self.podcast_id).await?;

          // Process the uploaded podcast...

          Ok(())
      }
  }
  ```
  (docs/queues.md:326-346)
- Feature flags / setup:
  - Default connection `database`; env vars `QUEUE_CONNECTION`, `DB_QUEUE_CONNECTION`, `DB_QUEUE_TABLE`, `DB_QUEUE`, `REDIS_QUEUE_CONNECTION`, `REDIS_QUEUE`, `DB_QUEUE_FAILED_CONNECTION`, `DB_QUEUE_FAILED_TABLE` (docs/queues.md:80-87).
  - Drivers `database`, `redis` (feature `redis`), `sqs` (feature `sqs`), `cloud` (feature `sqs`), `sync`, `discard` (docs/queues.md:96-103). Cargo lines: `features = ["database-postgres", "redis"]` and `["database-postgres", "sqs"]` (docs/queues.md:196, 220).
  - Migration `database/migrations/0001_01_01_000002_create_jobs_table.rs` containing `laravel::queue::tables!();` (creates `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs`), then `laravel migrate` (docs/queues.md:110-121).
  - SQS env vars: `AWS_DEFAULT_REGION`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `SQS_PREFIX`, `SQS_SUFFIX`, `SQS_QUEUE`, `AWS_ENDPOINT_URL_SQS`, `SQS_OVERFLOW_ENABLED`, `SQS_OVERFLOW_STORE` (docs/queues.md:225-233); Cloud: `CLOUD_QUEUE_OVERFLOW_ENABLED` (docs/queues.md:282).
  - Commands: `laravel queue:work [connection] --queue= --concurrency= --sleep= --max-jobs= --max-time= --stop-when-empty` (docs/queues.md:1189-1224), `queue:restart`, `queue:pause`, `queue:continue` (`--all`), `queue:failed`, `queue:retry {id|all}`, `queue:forget`, `queue:flush --hours=`, `queue:clear redis --queue=emails`, `queue:retry-batch`, `queue:prune-batches --hours= --unfinished= --cancelled=` (docs/queues.md:1280-1349, 1162, 1177-1181); `npm run dev` for local (docs/queues.md:1200-1204).
- Differs from PHP Laravel:
  - Jobs are structs with `#[derive(Queueable)]` and a `#[job]` impl, auto-discovered; `handle(self)` consumes the job (docs/queues.md:321, 350).
  - Model fields serialize only the primary key and reload before `handle`; a missing row deletes the job unless `fail_when_missing_models` (docs/queues.md:376-406).
  - Dispatch inside `db::transaction` waits for commit and is discarded on rollback (docs/queues.md:492).
  - Job name defaults to the module path; use `#[job(name = "..")]` and `#[serde(default)]` / `#[serde(alias)]` for queue payload compatibility (docs/queues.md:419-440).
  - Retries and timeouts are options on `#[job]`; default is one attempt, timeout 60 seconds (docs/queues.md:587, 611).
  - Chains and batches are `queue::chain(..)` / `queue::batch(..)` with tuple or iterator arguments and `#[callback]` types instead of closures (docs/queues.md:851, 943, 977).
  - Tests route to the `sync` connection by default (docs/queues.md:1654).
- Notes:
  - Releases count toward `tries`; use `retry_for` for jobs that release often (docs/queues.md:689).
  - `release`, `delete`, `fail` take effect only when `handle` returns `Ok(())`; `TooManyAttempts` returned auto-releases (docs/queues.md:693).
  - Timeouts cancel only at `.await` points; move CPU-bound work to `task::spawn_blocking` (docs/queues.md:620).
  - `block_for` is not supported on Redis Cluster (docs/queues.md:212).
  - SQS FIFO queues (names ending `.fifo`) do not support per-message delays; messages are limited to 1 MiB unless overflow is enabled (docs/queues.md:242, 270, 275). SQS counts are approximate (docs/queues.md:1321).
  - `sync` connection ignores delays and does not dispatch queue events; `dispatch_sync` also does not (docs/queues.md:485, 1423).
  - Debounce, error counts, restart and pause state use the default cache store; use `database` or `redis`, not `memory` (docs/queues.md:582, 636, 1283, 1301).
  - Make chain jobs idempotent (docs/queues.md:897-898); `finally` callbacks may rerun after a batch retry (docs/queues.md:1165).
  - Failed jobs on Laravel Cloud are tracked in its dashboard, not `failed_jobs` (docs/queues.md:182, 1352-1353).
  - Supervisor stop timeout should exceed twice the longest job `timeout`; abandoned jobs are reclaimed about a minute later (docs/queues.md:1263-1265).
  - Test attempts run once, without retrying or invoking `failed` (docs/queues.md:1714).
- See also: tasks.md, events.md, context.md, rate-limiting.md, scheduling.md, database.md, cache.md, redis.md, console.md, errors.md, configuration.md, http-client.md, development.md.

## Rate Limiting (`rate-limiting.md`)

URL: https://laravel.com/rust/docs/rate-limiting

- Purpose: cap how often a route or piece of code can run, with a token-bucket algorithm backed by the cache store.
- Key APIs:
  - `laravel::http::middleware::Throttle`: `per_minute(n)`, `per_second`, `per_hour`, `per_day`, `per(100, 5.minutes())`, `new(limit)`, `.bucket("..")`, `.by(..)`, `.global()`, `.and(Limit::per_day(100))`, `.handle(request, next)` (docs/rate-limiting.md:39, 43, 62, 98, 112, 141-142).
  - `laravel::rate_limit::Limit` (`Limit::per_minute(5)`, `Limit::per_second(14)`, `Limit::per_day(100)`) (docs/rate-limiting.md:98, 219, 288).
  - `laravel::rate_limit` functions: `attempt(&key, limit)` (nested result `Ok(Quota)` / `Err(TooManyAttempts)`, use `.await??`), `check`, `hit`, `clear` (docs/rate-limiting.md:212-219, 230-262).
  - `TooManyAttempts` error with `retry_after()`; renderable via `errors.render(|error: &TooManyAttempts, request, status| ..)` (docs/rate-limiting.md:187-195).
  - `without_middleware::<Throttle>()` to exclude a route (docs/rate-limiting.md:68); `Authenticate::via::<ApiTokens>()` before the throttle (docs/rate-limiting.md:83-84); `#[middleware]` for dynamic limits (docs/rate-limiting.md:130).
  - Responses: `X-RateLimit-Limit`, `X-RateLimit-Remaining`, `429` with `Retry-After` (docs/rate-limiting.md:178-185).
  - Testing: `app.travel(2.minutes())`, `.with_ip([203, 0, 113, 7])`, `.acting_as(&user)`, `assert_status(429)`, `assert_header("x-ratelimit-remaining", "0")`, `assert_error::<TooManyAttempts>()` (docs/rate-limiting.md:331-348).
- Canonical pattern:
  ```rust
  use laravel::http::middleware::Throttle;

  pub fn routes(route: &mut Router) {
      route
          .post("/messages", messages::store)
          .middleware(Throttle::per_minute(60));
  }
  ```
  (docs/rate-limiting.md:34-40)
- Feature flags / setup: uses the default cache store; memory, database and Redis stores support it (docs/rate-limiting.md:26). No Cargo features or env vars named on the page.
- Differs from PHP Laravel:
  - Throttling is a `Throttle` middleware value attached with `.middleware(..)`, with `bucket`, `by`, `global` builders instead of named limiter callbacks (docs/rate-limiting.md:39, 62, 112, 141).
  - Direct API returns a nested result; `??` produces the same 429 as `Throttle` (docs/rate-limiting.md:212-219).
  - Custom 429 responses are rendered by registering a renderer for the `TooManyAttempts` error in `with_errors` (docs/rate-limiting.md:187-195).
  - Inside a queued job, `rate_limit::attempt(..).await??` auto-releases the job (docs/rate-limiting.md:273-288).
- Notes:
  - Token bucket, not a fixed window reset (docs/rate-limiting.md:45).
  - Keyed by user ID when authenticated, otherwise IP via trusted proxies; attach `Throttle` after `Authenticate::via` (docs/rate-limiting.md:74-76).
  - Routes with the same limit share a counter unless `bucket` is set (docs/rate-limiting.md:57).
  - Use `database` or `redis` in production; memory is for dev and tests (docs/rate-limiting.md:26).
  - Use `retry_for` rather than `tries` for rate-limited jobs; a slot past the window fails the job with `TooManyAttempts` (docs/rate-limiting.md:297).
  - Tests use an isolated in-memory cache; requests come from `127.0.0.1` by default (docs/rate-limiting.md:319, 343).
- See also: cache.md, middleware.md, authentication.md, errors.md, queues.md, validation.md, testing.md.

## Task Scheduling (`scheduling.md`)

URL: https://laravel.com/rust/docs/scheduling

- Purpose: define recurring tasks in code (`#[schedule::tasks]`), run by a single per-minute `schedule:run` cron entry.
- Key APIs:
  - `#[schedule::tasks] fn schedule(schedule: &mut Schedule)`, optionally `config: &Config` as second parameter (docs/scheduling.md:41-42, 86-87).
  - Task kinds: `schedule.call(fn_or_closure)`, `.command("emails:send Taylor --force")`, `.exec("node").args([..])`, `.shell("..")`, `.job(SendWeeklyDigest)` with `.on_queue(..)`, `.on_connection(..)` (docs/scheduling.md:43-143, 99-153).
  - Frequencies: `cron(..)`, `every_second()`, `every_minute()`, `every_five_minutes()`, `hourly()`, `hourly_at(17)`, `daily()`, `daily_at("13:00")`, `twice_daily(1, 13)`, `weekly()`, `weekly_on(Weekday::Monday, "08:00")`, `monthly()`, `monthly_on(4, "15:00")`, `days_of_month([..])`, `twice_monthly(..)`, `last_day_of_month(..)`, `quarterly()`, `yearly()`, `yearly_on(6, 1, "17:00")` (docs/scheduling.md:192-208); day filters `weekdays`, `weekends`, `mondays`..`sundays`, `days([..])`, `at("13:00")` (docs/scheduling.md:210).
  - Constraints: `between`, `unless_between`, `environments([..])`, `when(async || ..)`, `skip(async || ..)` (docs/scheduling.md:219-243).
  - `without_overlapping()`, `without_overlapping_for(10.minutes())`, `.name(..)`, `schedule.use_cache("database")`, `on_one_runner()`, `blocking()` (docs/scheduling.md:266, 276, 291, 311, 340).
  - Output and hooks: `send_output_to(..)`, `append_output_to(..)`, `before`, `after`, `on_success`, `on_failure` with `Event<TaskResult>` (`error`, `exit_code`, `duration`, `output`; `TaskOutput` has `text()`, `bytes()`, `stream()`, `path()`; `result.succeeded()`) (docs/scheduling.md:373-432).
  - Events in `laravel::schedule::events`: `ScheduledTaskStarting`, `ScheduledTaskFinished`, `ScheduledTaskSkipped`, `ScheduledTaskFailed` (docs/scheduling.md:437-459).
  - Packages: `app.schedule().command("reports:generate").daily_at("06:00")` (docs/scheduling.md:475).
  - Commands: `schedule:run`, `schedule:work`, `schedule:list` (`-v`, `--json`), `schedule:clear-cache`, `schedule:interrupt` (docs/scheduling.md:158-181, 299, 365).
- Canonical pattern:
  ```rust
  use laravel::db;
  use laravel::schedule::{self, Schedule};

  #[schedule::tasks]
  fn schedule(schedule: &mut Schedule) {
      schedule.call(prune_recent_users).daily();
  }

  async fn prune_recent_users() -> laravel::Result<()> {
      db::table("recent_users").delete().await?;

      Ok(())
  }
  ```
  (docs/scheduling.md:38-51)
- Feature flags / setup:
  - Schedule lives in `src/console/mod.rs`, discovered automatically (docs/scheduling.md:35).
  - Cron: `* * * * * cd /path/to/your-app && ./your-app schedule:run >> /dev/null 2>&1` (docs/scheduling.md:161); local: `laravel schedule:work` (docs/scheduling.md:175).
  - `without_overlapping`, `on_one_runner` and `schedule:interrupt` need a shared cache store (`database` or `redis`); `database` needs its lock table (docs/scheduling.md:269-271, 314, 368).
  - No Cargo features named.
- Differs from PHP Laravel:
  - Schedule is declared with the `#[schedule::tasks]` attribute in `src/console/mod.rs` rather than a kernel/routes file (docs/scheduling.md:35).
  - Callbacks are async functions or closures with `Inject<T>` / `Section<T>` injection, run in a fresh application context (docs/scheduling.md:53).
  - Separate task kinds `command`, `exec` (with `args`), `shell` instead of a single call style (docs/scheduling.md:99-122).
  - All frequencies are evaluated in UTC; local-time handling is done by a `when` predicate (docs/scheduling.md:190, 249-257).
  - Schedule tests call the underlying function, command or job directly (docs/scheduling.md:485-533).
- Notes:
  - Due tasks run concurrently; failures are reported and the rest continue; no backfill of missed minutes (docs/scheduling.md:164).
  - Overlap locks expire after 24 hours; callbacks using `without_overlapping` or `on_one_runner` need an explicit `name` (docs/scheduling.md:282, 294, 321).
  - `schedule:clear-cache` also releases locks of running tasks (docs/scheduling.md:296).
  - `on_one_runner` only deduplicates within one minute (docs/scheduling.md:316).
  - Sub-minute tasks keep `schedule:run` alive for the rest of the minute; a running iteration makes the scheduler skip the next tick (docs/scheduling.md:355). Use `schedule:interrupt` in deploys (docs/scheduling.md:362).
  - Callbacks run in the `schedule:run` process, so use queued jobs for long work (docs/scheduling.md:130).
  - Laravel Cloud can run the scheduler without cron (docs/scheduling.md:167).
  - Inline closures cannot be tested; extract a named `pub async fn` (docs/scheduling.md:487).
  - A task counts as failed on error, panic or nonzero exit; a failing `before` hook skips the task (docs/scheduling.md:392).
- See also: console.md, queues.md, packages.md, cache.md, tasks.md, events.md, errors.md, logging.md, configuration.md, filesystem.md, mail.md, testing.md.

## WebSockets (`websockets.md`)

URL: https://laravel.com/rust/docs/websockets

- Purpose: run Reverb, a local Pusher-protocol WebSocket server, for developing broadcasting and Echo features.
- Key APIs:
  - Console command `laravel reverb:start` with `--host`, `--port`, `--path`, `--debug` (docs/websockets.md:215, 223, 229, 240).
  - Config types `laravel::config::reverb::{App, ClientEvents, Reverb}`: `Reverb::from_env(env)`, `App::new(id, key, secret)`, fields `allowed_origins`, `client_events` (`ClientEvents::None`), `reverb.apps.push(..)`, `#[config::section]`, `env.require::<String>(..)` (docs/websockets.md:185-205).
  - Auth endpoint `POST /broadcasting/auth`, authorization callbacks in `src/routes/channels.rs` (docs/websockets.md:36, 41).
- Canonical pattern:
  ```shell
  laravel reverb:start
  ```
  (docs/websockets.md:214-216) with credentials in `.env`:
  ```ini
  REVERB_APP_ID=my-app-id
  REVERB_APP_KEY=my-app-key
  REVERB_APP_SECRET=my-app-secret
  ```
  (docs/websockets.md:65-69)
- Feature flags / setup:
  - Cargo feature `reverb`, off by default: `laravel-rust = { version = "0.1", features = ["database-postgres", "redis", "sqs", "reverb"] }`; it registers `reverb:start` (docs/websockets.md:46-53).
  - Required env: `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`; `reverb:start` exits with an error if unset (docs/websockets.md:63, 71). Browsers use `VITE_REVERB_APP_KEY` (docs/websockets.md:73).
  - Address: `REVERB_SERVER_HOST`, `REVERB_SERVER_PORT` (default `0.0.0.0:8080`) versus `REVERB_HOST`, `REVERB_PORT` (client side), `REVERB_SERVER_PATH`, `REVERB_MAX_REQUEST_SIZE` (default 10000) (docs/websockets.md:78-95).
  - TLS: `REVERB_SERVER_TLS_CERT`, `REVERB_SERVER_TLS_KEY`, `REVERB_SCHEME=https`; example uses `mkcert -install` and `mkcert localhost` (docs/websockets.md:100-121).
  - Limits: `REVERB_APP_ALLOWED_ORIGINS`, `REVERB_APP_PING_INTERVAL` (60), `REVERB_APP_ACTIVITY_TIMEOUT` (30), `REVERB_APP_MAX_MESSAGE_SIZE` (10000), `REVERB_APP_MAX_CONNECTIONS`, `REVERB_APP_MAX_CHANNELS_PER_CONNECTION` (1000) (docs/websockets.md:126-145).
  - Client events: `REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM` = `members` (default) / `all` / `none` (docs/websockets.md:150-159).
  - Rate limiting: `REVERB_APP_RATE_LIMITING_ENABLED`, `REVERB_APP_RATE_LIMIT_MAX_ATTEMPTS`, `REVERB_APP_RATE_LIMIT_DECAY_SECONDS`, `REVERB_APP_RATE_LIMIT_TERMINATE` (docs/websockets.md:167-174).
  - Multiple apps: `src/config/reverb.rs` plus `mod reverb;` in `src/config/mod.rs` (docs/websockets.md:179-207).
  - Run a web server and queue worker alongside; `laravel dev` starts web server, queue worker and Vite (docs/websockets.md:232).
- Differs from PHP Laravel: the page states no explicit PHP comparison; it only shows the server as a Cargo feature and `laravel reverb:start`, with multi-app config in a Rust `Reverb`/`App` config section instead of an array (docs/websockets.md:46-53, 179-205).
- Notes:
  - Local development only: single process, in-memory state, no multi-server scaling (docs/websockets.md:26, 248).
  - Production uses managed Reverb on Laravel Cloud by changing `REVERB_*` env vars; the `reverb` feature is not needed to publish to it (docs/websockets.md:53, 250).
  - Broadcast events go through the queue by default, so a queue worker must run (docs/websockets.md:232).
  - Keep `REVERB_APP_SECRET` server side (docs/websockets.md:73).
  - Origin entries are hostnames, not URLs; connections without an `Origin` header are rejected when a pattern is set (docs/websockets.md:132).
- See also: broadcasting.md, queues.md, development.md, configuration.md.

## Workflows (`workflows.md`)

URL: https://laravel.com/rust/docs/workflows

- Purpose: durable multi-day processes written as one async function; steps are persisted and replayed across sleeps, waits, deploys and restarts, running on the existing queue workers.
- Key APIs:
  - `#[derive(Queueable)]` struct plus `#[workflow]` impl with `async fn handle(self, run: &Run) -> laravel::Result<T>` (`T` serializable); optional `async fn failed(self, error: &laravel::Error, ..)`; options `name = ".."`, `queue = ".."` (docs/workflows.md:47-65, 207-218, 224-235).
  - Start: `Workflow { .. }.start().await?` returns `RunId`; `.on_connection()`, `.on_queue()`, `.delay()`, `.unique(key)` (returns `Started::New(id)` / `Started::Existing(id)`, `started.id()`), `.attribute(k, v)`, `.purge_when_finished()`, `.claim(token)` (docs/workflows.md:241-265, 280-293, 301-305, 325-328, 645-649).
  - `run.step(name, future)` with `.tries(n)`, `.backoff([..])`, `.timeout(..)`; `run.sleep(..)`, `run.sleep(..).named(..)`, `run.sleep_until(..)`; `run.set_attribute(k, v)`; `run.id()`, `run.started_at()` (docs/workflows.md:339, 367-372, 540-544, 312, 515).
  - Step failures: `workflow::retry_after(when, error)`, `workflow::fatal`, `workflow::StepFailed`, `workflow::current_step()` with `key()` and `attempt()` (docs/workflows.md:397, 432, 436, 410-421).
  - Wait/resume: `run.wait_for::<T>(token)` (`.timeout(span)` gives `Option<T>`), `workflow::resume(token, value)` returning `Resumed::Delivered` / `Resumed::NotFound`, `workflow::waiting_for(token)`, `workflow::Token<T>` / `Token::new(..)`, `run.inbox_for::<T>(token)` with `next()`, `workflow::resume_url(token, value)` (`.expires(..)`, `.respond(handler, arg)`), `workflow::webhook_url(token)`, extractor `Resume<T>` (`value`, `outcome`) (docs/workflows.md:570, 591, 618-630, 676-680, 832, 711-712, 742, 768-789).
  - Inspect: `workflow::find(run_id)` returning `RunInfo` (`status()`, `steps()`, `output::<T>()`, `error()`, `attributes()`, `waiting_for()`, `purged()`), `workflow::cancel(run_id).reason(..)`, `RunId` as uuid column (docs/workflows.md:873-887).
  - Events in `laravel::workflow::events`: `RunCompleted`, `RunFailed`, `RunCancelled` (docs/workflows.md:945).
  - Store: `laravel::workflow::store::Store` trait (`create`, `claim`, `record`, `wait`, `stop_waiting`, `resume`, `waiting`, `set_attributes`, `renew`, `release`, `find`, `entries`, `list`, `cancel`, `retry`, `overdue`, `prune`), `app.workflow().extend("dynamodb", ..)`, `Workflow::from_env(env)`, `workflow.add_store(..)`, `DatabaseStore::new().connection(..)`, `StoreConfig::custom(..).settings(..)` (docs/workflows.md:970-1148, 187-196).
  - Testing: `workflow::fake()` (`assert_started`, `assert_started_where`, `assert_started_times`, `assert_nothing_started`), `app.workflow(..)` returning a run with `assert_sleeping`, `assert_completed`, `assert_completed_with`, `assert_failed`, `assert_failed_with`, `assert_retrying`, `assert_step_ran`, `assert_step_not_ran`, `assert_step_tries`, `advance()`, `resume(token, value)`, `assert_waiting_for(token)`, `.with_step(name, output)`, `.claim(token)` (docs/workflows.md:1160-1288).
- Canonical pattern:
  ```rust
  // src/workflows/onboard_user.rs
  use laravel::queue::Queueable;
  use laravel::time::ToSpan;
  use laravel::workflow::{Run, workflow};

  #[derive(Queueable)]
  pub struct OnboardUser {
      pub user_id: i64,
  }

  #[workflow]
  impl OnboardUser {
      async fn handle(self, run: &Run) -> laravel::Result<()> {
          run.step("send welcome email", self.send_welcome_email()).await?;

          run.sleep(3.days()).await?;

          if run.step("count projects", self.count_projects()).await? == 0 {
              run.step("send tips", self.send_tips()).await?;
          }

          Ok(())
      }
  }
  ```
  (docs/workflows.md:42-66)
- Feature flags / setup:
  - Needs a queue worker on a connection with delayed jobs (`database`, `redis`, `sqs`) (docs/workflows.md:78).
  - Migration containing only `laravel::workflow::tables!();` (e.g. `database/migrations/2026_01_01_000000_create_workflow_tables.rs`); tables `workflow_runs`, `workflow_steps`, `workflow_waits`, `workflow_resumes`, `workflow_attributes` (docs/workflows.md:83-173).
  - Env: `DB_WORKFLOW_CONNECTION`, `WORKFLOW_STORE` (default `database`, `memory` in tests) (docs/workflows.md:176, 181).
  - Commands: `workflow:list` (`--status`, `--name`, `--attribute`, `--json`), `workflow:show {id}`, `workflow:retry {id}`, `workflow:cancel {id}` (`--reason`, `--limit` default 50, `--force`), `workflow:recover`, `workflow:prune` (`--hours=72`); schedule `workflow:recover` every five minutes and `workflow:prune` daily (docs/workflows.md:913-938).
  - Workflows go in `src/workflows/` (docs/workflows.md:203).
- Differs from PHP Laravel: the page makes no PHP comparison; workflows are a function-style replayed `handle(self, &Run)` with persisted named steps, typed `Token<T>` waits, and signed resume/webhook URLs, running on the queue (docs/workflows.md:39-73, 676-760).
- Notes:
  - `handle` replays from the top each advance; do all I/O inside steps, branch only on inputs and recorded results, keep step names and tokens unique, avoid `task::select!` and spawned tasks around steps (docs/workflows.md:510-517).
  - Steps must be idempotent: a crash before recording reruns them; use `workflow::current_step().key()` as an idempotency key (docs/workflows.md:404-419).
  - Default step retry is three tries with 10 second and 1 minute backoffs (docs/workflows.md:364).
  - Assign a stable `name` before production, or renaming orphans active runs (docs/workflows.md:216).
  - Editing a workflow with runs in flight: add/remove/rename step, output type change, rewrite effects tabulated (docs/workflows.md:524-530).
  - SQS FIFO queues do not support delays and the `sync` connection pauses at the first sleep (docs/workflows.md:547).
  - A wait token is an identifier, not a secret; protect resume routes with a policy or signed URL, and signed URLs can be triggered by email link scanners (docs/workflows.md:606, 794).
  - Only one active run may own a token; early resumes need `claim` at start (docs/workflows.md:616, 642-651).
  - Inbox reads through two separate `Inbox` handles fail the run; deduplicate votes yourself (docs/workflows.md:516, 859).
  - Attribute values should be short and non-sensitive (docs/workflows.md:317).
  - Tests use the `memory` store and `sync` connection by default (docs/workflows.md:1155).
- See also: queues.md, migrations.md, scheduling.md, events.md, tracing.md, authorization.md, context.md, testing.md.

# Database

## Database (`database.md`)

URL: https://laravel.com/rust/docs/database

- Purpose: SQLx-based connections, raw `db::query!` SQL, type mapping, transactions, multiple and read/write connections, query listeners, native SQLx escape hatch (docs/database.md:38).
- Key APIs:
  - `db::query!("SELECT ... {id}")`: captures Rust vars as bound parameters; no compile-time schema check (docs/database.md:178, docs/database.md:196).
  - Executors: `.select()`, `.select_one()`, `.scalar::<T>()`, `.select_result_sets()` (rows in `.rows`) (docs/database.md:201, docs/database.md:220, docs/database.md:228); `.insert()`, `.update()`, `.delete()` (update/delete return rows affected), `.statement()`, `.unprepared()` (no bindings) (docs/database.md:244, docs/database.md:265, docs/database.md:268).
  - Capture syntax: `{email}`, `{user.id}`, `{...roles}` (list spread; empty list errors), `{...users(name, email)}` bulk insert after `VALUES`, `{{`/`}}` literal braces (docs/database.md:282, docs/database.md:284, docs/database.md:296, docs/database.md:316).
  - `db::FromRow` derive, `#[db(rename = "...")]`, `#[db(json)]`; `.select_as::<T>()`, `.select_one_as()` (docs/database.md:328, docs/database.md:359).
  - `Newtype` derive (prelude) (docs/database.md:372); `db::Decode` trait with `fn decode(row: &AnyRow, index: usize) -> laravel::Result<Self>` (docs/database.md:388).
  - Returning: `insert_returning_id()`, `insert_returning_as`/`insert_returning_all_as`, `update_returning_as`/`update_returning_all_as`, `delete_returning_as`/`delete_returning_all_as`, raw variants without `_as` (docs/database.md:408, docs/database.md:436, docs/database.md:442).
  - `db::Json` derive (JSON column); `Enum` derive (prelude, follows serde rename); `laravel::str::Uuid`, `laravel::str::Ulid`, `str::uuid()`, `str::ulid()` (docs/database.md:460, docs/database.md:493, docs/database.md:535).
  - Time types `time::civil::Date`, `Time`, `DateTime`, `time::Timestamp` (docs/database.md:581); `laravel::numeric::Decimal` (docs/database.md:593).
  - Streaming: `.each(async |row| {..})`, `.cursor()`, `.cursor_as::<T>()`; `laravel::stream::TryStreamExt` (docs/database.md:624, docs/database.md:638, docs/database.md:656).
  - Errors: `laravel::Error`; `db::is_unique_violation`, `db::is_foreign_key_violation`, `db::is_check_violation`, `db::is_lost_connection` (docs/database.md:679, docs/database.md:709).
  - Transactions: `db::transaction(async |tx| ..)`, `db::query!(tx, "...")`, `db::transaction_with_attempts(3, ..)` (closure must be `Clone`), `db::after_commit(async move || ..)` (`AfterCommitError`), `db::begin()`, `transaction.begin()` (savepoint), `.commit()`, `.rollback()`, `transaction.scope(async |tx| ..)`, `db::default_connection()?.outside_transaction()` (docs/database.md:719, docs/database.md:777, docs/database.md:799, docs/database.md:829, docs/database.md:851, docs/database.md:770).
  - Connections: `db::connection(name)?`, `db::default_connection()?`, `connection.driver()` with `db::Driver::{Postgres, MySql, MariaDb, Sqlite}`, `db::using_connection(name, future)`, `DatabaseManager` (`add_connection`, `remove_connection`, `connect`) via `Inject<DatabaseManager>` (docs/database.md:856, docs/database.md:872, docs/database.md:895, docs/database.md:915, docs/database.md:931).
  - Config: `laravel::config::database::{ConnectionConfig, Database}`, `Database::from_env(env)`, `database.add_connection(name, ConnectionConfig)`, `.max_connections(n)`, `.acquire_timeout`, `.idle_timeout`, `.max_lifetime`, `.time_precision(n)`, `ConnectionConfig::postgres/mysql/mariadb/sqlite(options)`, `.initialize(sql)`, `#[config::section]` (docs/database.md:87, docs/database.md:113, docs/database.md:130, docs/database.md:147, docs/database.md:173).
  - Replicas: `.read(Endpoint::hosts([..]))`, `Endpoint::new(url)`, `.sticky(true)`, `env.get::<Endpoint>("...")`, `.use_write_connection()`, `use_write_connection_when_reading(true)` (docs/database.md:983, docs/database.md:996, docs/database.md:1002, docs/database.md:1015).
  - `laravel::http::middleware::PreventStaleDatabaseReads` (`::default()`, `::new(5.seconds())`), appended to the `web` group (docs/database.md:1020, docs/database.md:1037).
  - `db::listen(|query| ..)` with `QueryInfo` fields `connection`, `sql`, `elapsed`, `location`, `bindings` (each binding: `type_name`, `value` None by default) (docs/database.md:1045, docs/database.md:1073).
  - Native SQLx: `laravel::db::sqlx`, `db::default_connection_for::<Postgres>()`, `db::connection_for`, `.query(sql).bind(..).select()`, `connection.acquire()`, `tx.native()`, `connection.set_record_modification_state(true)` (docs/database.md:1078, docs/database.md:1094, docs/database.md:1104, docs/database.md:1106).
- Canonical pattern:
  ```rust
  use laravel::db;
  use laravel::prelude::*;

  pub async fn show(Params(id): Params<i64>) -> laravel::Result<String> {
      let user = db::query!("SELECT id, name FROM users WHERE id = {id}")
          .select_one()
          .await?
          .or_abort(404)?;

      let name: String = user.try_get("name")?;

      Ok(name)
  }
  ```
  (docs/database.md:180-194)
- Feature flags / setup:
  - Cargo features on `laravel-rust`: `database-postgres`, `database-mysql` (MySQL and MariaDB), `database-sqlite`; without one the `laravel::db` module does not exist (docs/database.md:57-70).
  - Env: `DB_CONNECTION`, `DATABASE_URL` (driver chosen by scheme `postgres://`, `mysql://`, `mariadb://`, `sqlite:`) (docs/database.md:45-52); `DB_MAX_CONNECTIONS` (default pool 10) (docs/database.md:107); `DB_TIME_PRECISION` 0 to 6, default 6 (docs/database.md:124); `DB_READ_HOSTS`, `DB_WRITE_URL`, `DB_STICKY` (docs/database.md:956-979).
  - Config file `src/config/database.rs` (docs/database.md:45); SQLite URL `sqlite://storage/app/database.sqlite?mode=rwc` (docs/database.md:79).
  - `PreventStaleDatabaseReads` registered in `src/app.rs` via `.with_middleware(|middleware, _| ..)`; must run after `StartSession` (docs/database.md:1020-1040). Listener registered in `.booted(async |_| ..)` in `src/app.rs` (docs/database.md:1045).
- Differs from PHP Laravel:
  - Raw SQL is a macro with captured Rust variables, not `?` placeholders plus a bindings array (docs/database.md:178).
  - Rows map to typed structs via `db::FromRow` derive rather than stdClass/arrays (docs/database.md:328).
  - Transactions take an async closure and nested calls become savepoints; no `DB::` facade, functions live in `laravel::db` (docs/database.md:719, docs/database.md:765).
  - Raw SQL is not translated across engines; branch on `connection.driver()` (docs/database.md:872).
  - Connection pools open lazily on first query (docs/database.md:115).
- Notes:
  - `db::query!` does not check SQL against the schema at compile time (docs/database.md:196).
  - `each` closure cannot mutate outside variables; holds a pool connection until done (docs/database.md:638).
  - Inside a transaction: `task::spawn` queries fail; on MySQL/SQLite a query inside an `each` closure fails; MySQL implicitly commits on schema-changing statements (docs/database.md:767-772).
  - After-commit callbacks are in memory, lost if the process stops; use queued jobs for durable work (docs/database.md:822).
  - `RETURNING`: PostgreSQL and SQLite on INSERT/UPDATE/DELETE, MariaDB on INSERT/DELETE, MySQL none (docs/database.md:455).
  - Native-connection queries skip query listeners and sticky reads (docs/database.md:1106).
  - Changing `DB_TIME_PRECISION` after migrations needs a migration using `.precision(n).change()` (docs/database.md:141-142).
- See also: queries.md, models.md, migrations.md, schema.md, prelude.md, time.md, validation.md, queues.md, events.md, testing.md.

## Database: Query Builder (`queries.md`)

URL: https://laravel.com/rust/docs/queries

- Purpose: fluent, typed query builder (`db::table`) that generates driver-specific SQL; models build on it (docs/queries.md:34-36).
- Key APIs:
  - Start: `db::table("users")`; terminal methods `get::<T>()`, `first::<T>()`, `find::<T>(id)`, `sole::<T>()` (404 none, 500 several), `value::<T>(col)`, `pluck::<T>(col)`, `exists()` (docs/queries.md:38, docs/queries.md:81-89).
  - Aggregates: `count()` (u64), `avg` (`Option<f64>`), `min`, `max`, `sum` (generic `Option<T>`), `col("x").count_distinct()` (docs/queries.md:133, docs/queries.md:150).
  - Chunking: `chunk_by_id::<T>(size, "id")`, `lazy_by_id::<T>(size, col("id").desc())`, `chunk(size)` (needs `order_by`), `cursor` (docs/queries.md:155-185).
  - Select: `select([..])` / tuple, `add_select`, `distinct`, `col("total").sum().alias("x")`, `group_by([..])`, `having(..)` (docs/queries.md:190, docs/queries.md:199-205, docs/queries.md:591).
  - Conditions via `laravel::db::{col, Condition}`: `eq ne lt le gt ge like starts_with ends_with contains like_case_sensitive is_in is_not_in is_null is_not_null between is_distinct_from` (docs/queries.md:222-231, docs/queries.md:255); combine with `&`, `|`, `!`; `db::any`, `db::all`; `filter(Option<Condition>)` skips `None` (docs/queries.md:272, docs/queries.md:295).
  - Subqueries: `is_in(query)`, `db::expr(query)`, `.alias(..)`, `.asc()/.desc()` on a subquery, `db::exists(query)` (docs/queries.md:352-408).
  - JSON: `col("options->languages[0]")`, `json_contains`, `json_has_key`, `json_length` (docs/queries.md:414, docs/queries.md:424-431).
  - Dates: `date`, `time`, `year`, `month`, `day`, `is_past`, `is_future`, `is_today`, `is_before_today`, `is_after_today` (docs/queries.md:440, docs/queries.md:451).
  - Full-text: `db::search(columns, terms)` with `websearch()`, `phrase()`, `language(name)`, `boolean()`, `expanded()`, `relevance()` (docs/queries.md:475, docs/queries.md:499-506).
  - Vector: `db::vector(&embedding)`, `similar_to(column, &embedding, min_similarity)`, `col("embedding").cosine_distance(&embedding)`, `db::Vector` (docs/queries.md:518, docs/queries.md:531, docs/queries.md:547).
  - Ordering/paging: `order_by`, `latest`, `oldest`, `in_order_of(col, [..])`, `db::random()`, `unordered()`, `limit`, `offset`, `for_page(page, per_page)`, `paginate` (docs/queries.md:552-606).
  - Conditional: `when(bool, |q| ..)`, `when_some(Option, |q, v| ..)`; helper fns take/return `db::Builder` (docs/queries.md:611, docs/queries.md:622).
  - Joins: `join`, `left_join`, `right_join`, `cross_join`, `db::sub(query, alias)` (docs/queries.md:638-668).
  - Unions: `db::union([..])`, `db::union_all([..])` (docs/queries.md:673).
  - Raw: `db::raw!("... {name} {...list}")`, `.alias()`, `.desc()`; `laravel::db::sqlx::AssertSqlSafe` for dynamic SQL (docs/queries.md:698, docs/queries.md:722).
  - Writes: `insert(values!{..})` / array of rows, `insert_get_id(values!{..}, "id")`, `insert_or_ignore`, `insert_using([cols], query)`, `upsert(rows, [unique cols], [update cols] | values!)`, `db::excluded(col)`, `update(values!{..})`, `increment(col, n)`, `decrement`, `update_or_insert(lookup, values)`, `delete()`, `truncate()` (docs/queries.md:740-887).
  - Other: `.connection("reporting")`, `use_write_connection()`, `lock_for_update()`, `shared_lock()`, `skip_locked()`, `no_wait()`, `to_sql()?` returning an object with `.text()` (docs/queries.md:895, docs/queries.md:923, docs/queries.md:928, docs/queries.md:955, docs/queries.md:969).
- Canonical pattern:
  ```rust
  let users: Vec<User> = db::table("users")
      .filter(col("active").eq(true) & col("votes").gt(100))
      .order_by(col("created_at").desc())
      .limit(10)
      .get()
      .await?;
  ```
  (docs/queries.md:53-58; imports `laravel::db::{self, col}`, `User` derives `db::FromRow`, docs/queries.md:41-50)
- Feature flags / setup: none beyond a database driver feature (see database.md). Vector queries need PostgreSQL with `pgvector` or MariaDB 11.7+ (docs/queries.md:516). Full-text needs a `full_text` index created in a migration (docs/queries.md:483).
- Differs from PHP Laravel:
  - Conditions are values built with `col(..)` and operators (`&`, `|`, `!`), not `where(...)`/`orWhere` chains; multiple `filter` calls are AND-ed, each wrapped in parentheses (docs/queries.md:216, docs/queries.md:272-293).
  - Results decode into typed structs, tuples or single values, selected by turbofish/annotation (docs/queries.md:79-91, docs/queries.md:117).
  - A query is a plain Rust value: storable, clonable, only borrowed when run (docs/queries.md:64).
  - Write values use the `values!` macro (docs/queries.md:740).
- Notes:
  - Passing untrusted request input as a column name is unsafe; validate against an allowlist (docs/queries.md:207-208).
  - `insert_or_ignore` may suppress errors other than duplicate keys (docs/queries.md:797-798).
  - `update_or_insert` is not atomic; prefer `upsert` (docs/queries.md:875).
  - Table-level updates and deletes cannot include joins, `having`, unions, ordering or limits; model queries wrap in a subquery (docs/queries.md:877).
  - MySQL `boolean()` search errors on ordinary input like `C++` (docs/queries.md:510-511); search methods of another database fail at run time (docs/queries.md:508).
  - `chunk` only when the loop does not change matching rows (docs/queries.md:185); `db::any` of an empty list matches no rows (docs/queries.md:328).
  - `skip_locked`/`no_wait` require MySQL 8.0+ (`skip_locked` MariaDB 10.6+); SQLite has no row locks (docs/queries.md:953-955).
  - Parameter limits for batch insert: 65,535 (PostgreSQL, MySQL), 32,766 (SQLite) (docs/queries.md:778).
- See also: database.md, models.md, pagination.md, schema.md.

## Database: Pagination (`pagination.md`)

URL: https://laravel.com/rust/docs/pagination

- Purpose: offset, simple and cursor paginators over the query builder and models, with JSON/view/Inertia rendering (docs/pagination.md:22).
- Key APIs:
  - `.paginate::<T>(n)` on `db::table` (model queries: `.paginate(n)`) returning `laravel::pagination::Paginator<T>`; `.simple_paginate::<T>(n)` returning `SimplePaginator`; `.cursor_paginate(n)` returning `CursorPaginator` (docs/pagination.md:47, docs/pagination.md:68, docs/pagination.md:100, docs/pagination.md:128-134).
  - Common methods: `items()`, `into_items()`, `per_page()`, `has_more_pages()`, `previous_page_url()`, `next_page_url()`, `map(f)`, `with_query_string()`, `appends(query)`, `with_path(path)` (docs/pagination.md:164-169).
  - Offset paginators: `current_page()`, `url(page)`; `Paginator`: `total()`, `last_page()`, `on_each_side(count)`; `CursorPaginator`: `previous_cursor()`, `next_cursor()`, `on_first_page()` (docs/pagination.md:173-191).
  - Builder-side: `.page_name("users")` (or `cursor_name`), `.page(Option<u64>)` (or `cursor`) (docs/pagination.md:239, docs/pagination.md:260-272).
  - Manual: `pagination::current_page()`, `Paginator::new(items, total as u64, 15, page)` (docs/pagination.md:281, docs/pagination.md:304).
  - Inertia: `inertia::scroll_with(async || ..)`, `inertia::scroll(paginator)`, `inertia::lazy(async || ..)`, `inertia::render`, `props!` (docs/pagination.md:452-469).
  - `#[laravel::query]` for query-string filters, `Query<Filters>` extractor (docs/pagination.md:202-218).
- Canonical pattern:
  ```rust
  pub async fn index() -> laravel::Result<Json<Paginator<Subscriber>>> {
      let subscribers = db::table("subscribers")
          .order_by("email")
          .paginate::<Subscriber>(15)
          .await?;

      Ok(Json(subscribers))
  }
  ```
  (docs/pagination.md:44-51)
- Feature flags / setup: none. Page read from request `page` query parameter (docs/pagination.md:22). Cursor read from `cursor` query parameter (docs/pagination.md:128).
- Differs from PHP Laravel:
  - Paginators are typed (`Paginator<T>`); per-model `paginate` needs no row type (docs/pagination.md:80).
  - `page_name`/`page` are chained on the builder future before `.await` (docs/pagination.md:243-246, docs/pagination.md:272); `appends` takes key-value pairs or a `Serialize` struct (docs/pagination.md:202).
  - Links rendered with template `link.label | safe` loops or Inertia `Link`, not a `links()` Blade helper (docs/pagination.md:373-386, docs/pagination.md:422-445).
- Notes:
  - Always add an explicit `order_by` (docs/pagination.md:30).
  - `paginate` runs a second count query; `simple_paginate` skips it (docs/pagination.md:68).
  - Cursor pagination: order by a unique column combination; model queries default to primary-key order; ordered columns must be non-nullable; `db::table` queries must select them; only previous/next links (docs/pagination.md:153-155).
  - `SimplePaginator` JSON omits `last_page`, `last_page_url`, `links`, `total`; `CursorPaginator` serialises `data`, `path`, `per_page`, `next_cursor`, `next_page_url`, `prev_cursor`, `prev_page_url` (docs/pagination.md:368).
  - Prefer `scroll_with` over `scroll` when the page has other props (docs/pagination.md:469).
- See also: queries.md, models.md, model-relationships.md, requests.md, views.md, templates.md, Inertia infinite scroll docs (https://inertiajs.com/docs/v3/data-props/infinite-scroll).

## Database: Schema Builder (`schema.md`)

URL: https://laravel.com/rust/docs/schema

- Purpose: define and alter tables, columns, indexes, foreign keys and constraints once in Rust across PostgreSQL, MySQL, MariaDB and SQLite (docs/schema.md:29).
- Key APIs:
  - `tx.schema()` (on `AnyTransaction`), `db::default_connection()?.schema()`; `.create(name, |table| ..)`, `.alter(name, |table| ..)`, `.rename(from, to)`, `.drop(name)`, `.drop_if_exists(name)`, `.to_sql()` instead of awaiting (docs/schema.md:38-61, docs/schema.md:416, docs/schema.md:105-107).
  - Table options: `table.temporary()`, `table.engine(..)`, `table.charset(..)`, `table.collation(..)`, `table.comment(..)` (docs/schema.md:119-123).
  - Column types (docs/schema.md:135-159): `id()`, `increments`/`big_increments`/`medium_increments`/`small_increments`/`tiny_increments`, `integer`/`big_integer`/`medium_integer`/`small_integer`/`tiny_integer`, `float`, `double`, `decimal(name, total, places)`, `boolean`, `char`, `string`, `tiny_text`/`text`/`medium_text`/`long_text`, `enumeration(name, [..])`, `set`, `json`, `jsonb`, `date`, `time`, `time_tz`, `date_time`, `timestamp`, `timestamps()`, `soft_deletes()`, `year`, `binary`, `uuid`, `ulid`, `foreign_id`, `foreign_uuid`, `foreign_ulid`, `ip_address`, `mac_address`, `geometry`, `geography`, `vector(name, dimensions)`, `morphs`/`uuid_morphs`/`ulid_morphs` (+ `nullable_` forms), `remember_token()`.
  - Modifiers (docs/schema.md:198-213): `.nullable()`, `.default(value)`, `.use_current()`, `.use_current_on_update()`, `.stored_as(expr)`, `.virtual_as(expr)`, `.unsigned()`, `.auto_increment()`, `.starting_value(n)`, `.length(n)`, `.precision(n)`, `.comment(..)`, `.charset(..)`, `.collation(..)`, `.after(col)`, `.first()`, `.invisible()`, `.instant()`, `.lock(Lock::None)`, `.primary()`, `.unique()`, `.index()`, `.full_text()`, `.spatial_index()`; `table.after(column, |table| ..)` (docs/schema.md:215).
  - Changing: `.change()`, `.using(db::raw!(..))` (PostgreSQL cast) (docs/schema.md:275, docs/schema.md:287); `rename_column`, `drop_column` (name or list), `drop_timestamps`, `drop_soft_deletes`, `drop_remember_token`, `drop_morphs` (docs/schema.md:297-306).
  - Indexes: `primary`, `unique`, `index`, `full_text`, `spatial_index`, `vector_index(column)`; `.name(..)`, `.algorithm("gin")`, `.language("simple")`, `.online()`; `drop_index`, `drop_unique`, `drop_full_text`, `drop_spatial_index`, `drop_vector_index`, `drop_primary()`, `rename_index(old, new)` (docs/schema.md:329-367, docs/schema.md:476).
  - Foreign keys: `.constrained()`, `.references("users")`, `.references("orders", ["number"])`, `.column(..)`, `table.foreign([..])`, `cascade_on_delete/update`, `restrict_on_delete/update`, `null_on_delete/update`, `no_action_on_delete/update`, `.deferrable()`, `drop_foreign(name | [cols])`, `drop_constrained_foreign_id` (docs/schema.md:372-406, docs/schema.md:425).
  - `schema().without_foreign_key_constraints(async |_| ..)` (docs/schema.md:411-423).
  - Checks: `table.check(name, condition)`, `table.drop_check(name)` (docs/schema.md:439, docs/schema.md:444).
  - Vector: `tx.schema().ensure_vector_extension()`, `tx.driver() == Driver::Postgres` (docs/schema.md:449-456).
  - Large tables: `laravel::db::schema::Lock` (`Lock::None`, `Lock::Shared`), `.lock(..)`, `.instant()`, `.online()` (docs/schema.md:476-501).
  - Inspect: `has_table`, `has_column`, `has_columns`, `has_index`, `has_unique`, `has_view`, `tables()`, `views()`, `types()`, `columns(table)`, `indexes(table)`, `foreign_keys(table)` (docs/schema.md:518-525).
  - Column-to-Rust type table: `decimal` is `laravel::numeric::Decimal`, `uuid` is `laravel::str::Uuid`, `vector` is `laravel::db::Vector`, etc. (docs/schema.md:163-179).
- Canonical pattern:
  ```rust
  use laravel::db::AnyTransaction;

  pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
      tx.schema()
          .create("posts", |table| {
              table.id();
              table.foreign_id("user_id").constrained().cascade_on_delete();
              table.string("title");
              table.string("slug").unique();
              table.text("body").nullable();
              table.timestamp("published_at").nullable();
              table.timestamps();

              table.index(["user_id", "published_at"]);
          })
          .await
  }
  ```
  (docs/schema.md:34-51)
- Feature flags / setup: none beyond a driver feature. PostGIS needed for `geometry`/`geography` on PostgreSQL (docs/schema.md:156); `pgvector` extension for vector columns on PostgreSQL, MariaDB 11.7+ (docs/schema.md:449).
- Differs from PHP Laravel:
  - Schema calls run on `tx.schema()` and each is awaited separately; no `Schema::` facade, no `up`/`down` (docs/schema.md:31, docs/schema.md:54-59).
  - Enum column is named `enumeration`; `drop_column` takes a name or a list; `.default` accepts literal or `db::raw!` (docs/schema.md:143, docs/schema.md:304, docs/schema.md:228).
  - Chain nullable/modifiers before `constrained`/`references` because those transition the builder (docs/schema.md:383).
  - `.timestamp` stores UTC; `date_time` is wall-clock (docs/schema.md:147-148).
- Notes:
  - `.change()` replaces the full definition; omitted modifiers are removed (docs/schema.md:280).
  - SQLite rebuilds the table for alterations it cannot do in place (docs/schema.md:97).
  - Renaming a table does not rename its indexes or foreign keys (docs/schema.md:110).
  - `virtual_as` on PostgreSQL requires PostgreSQL 18+ (docs/schema.md:265).
  - MariaDB: at most one indexed vector column per table, must be `NOT NULL` (docs/schema.md:469).
  - `.online()` (PostgreSQL concurrent index) needs a non-transactional migration taking `&AnyConnection` (docs/schema.md:476).
  - Foreign key checks off: on PostgreSQL only `.deferrable()` keys are deferred; SQLite verifies at commit (docs/schema.md:425).
  - Introspected type names and defaults are in each engine's native format (docs/schema.md:527).
- See also: migrations.md, models.md, database.md, queries.md.

## Database: Migrations (`migrations.md`)

URL: https://laravel.com/rust/docs/migrations

- Purpose: forward-only Rust migration files in `database/migrations`, embedded in the binary and tracked in a `migrations` table (docs/migrations.md:27, docs/migrations.md:95).
- Key APIs:
  - `pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()>` (transactional) or `pub async fn migrate(db: &AnyConnection) -> laravel::Result<()>` (no transaction) (docs/migrations.md:51, docs/migrations.md:124).
  - `tx.driver()` with `laravel::db::Driver::{Postgres, Sqlite, MySql, MariaDb}`; `tx.query(sql).statement()`; `db.query(sql).statement()` (docs/migrations.md:147-160, docs/migrations.md:126).
  - Framework-table macros: `laravel::cache::tables!()`, `laravel::feature::table!()`, `laravel::queue::tables!()`, `laravel::session::table!()`, `laravel::workflow::tables!()` (docs/migrations.md:79, docs/migrations.md:84-88).
  - Registration: `Application::configure().with_migrations(laravel::db::migrations!("database/migrations"))`, `.with_schema(laravel::db::schema!("database/schema"))`; packages: `app.migrations().add(laravel::db::migrations!(..))` in a provider `register(&self, app: &mut Registrar)` (docs/migrations.md:253, docs/migrations.md:317, docs/migrations.md:283).
- Canonical pattern:
  ```shell
  laravel make:migration create_posts_table
  laravel migrate
  ```
  (docs/migrations.md:35, docs/migrations.md:172) plus the `migrate` function shown for schema.md (docs/migrations.md:49-63).
- Feature flags / setup:
  - Console commands: `make:migration` (`--create=posts`, `--table=posts`), `migrate`, `migrate:fresh` (`--seed`, `--seeder=<name>`, `--schema-path`, `--schema-only`), `migrate:status`, `schema:dump` (`--prune`, `--path`, `--without-migration-data`, `--database=<conn>`) (docs/migrations.md:35, docs/migrations.md:40, docs/migrations.md:172, docs/migrations.md:208, docs/migrations.md:213, docs/migrations.md:295-301, docs/migrations.md:305, docs/migrations.md:335).
  - Shared flags: `--database <conn>` on `migrate`, `migrate:fresh`, `migrate:status`; `--force` skips the prompt (production or `APP_ENV` unset, and database creation) (docs/migrations.md:180, docs/migrations.md:222-225, docs/migrations.md:231-234).
  - `build.rs` with `println!("cargo::rerun-if-changed=database/migrations");` (and `database/schema`) (docs/migrations.md:265-268, docs/migrations.md:322-326).
  - Squash needs `pg_dump`/`psql`, `mysqldump`/`mysql`, or `sqlite3` clients; schema file `database/schema/<connection>-schema.sql` (docs/migrations.md:301, docs/migrations.md:341).
  - No separate Cargo feature mentioned.
- Differs from PHP Laravel:
  - Forward-only: no `down` function, no rollback command (docs/migrations.md:95).
  - Migrations compile into the binary; deployed server needs no source files (docs/migrations.md:27); on a server invoke `./app migrate --force` rather than `laravel` (docs/migrations.md:234).
  - Migrations tracked by filename without `.rs` (docs/migrations.md:110).
  - Framework tables created by one-line macro migrations (docs/migrations.md:75-80).
- Notes:
  - Never edit or rename a migration that ran in a shared/production environment (docs/migrations.md:110).
  - MySQL/MariaDB implicit DDL commit can leave failed migrations half-applied; one table change per file (docs/migrations.md:70).
  - Non-transactional migrations are recorded only when `migrate` returns `Ok(())`; write them idempotently (docs/migrations.md:138).
  - `migrate` has no distributed lock; run from one server (docs/migrations.md:237).
  - `migrate:fresh` drops all tables, including ones created outside Laravel (docs/migrations.md:211).
  - `migrations!` embeds only `.rs` files directly in the directory; new/deleted files need the `build.rs` rerun hint (docs/migrations.md:258, docs/migrations.md:263).
  - `migrate:status` states: `ran`, `pending`, `pending, out of order`, `ran, not registered` (docs/migrations.md:190-198).
- See also: schema.md, seeding.md, database.md, cache.md, feature-flags.md, queues.md, session.md, workflows.md, packages.md, testing.md.

## Database: Seeding (`seeding.md`)

URL: https://laravel.com/rust/docs/seeding

- Purpose: populate the database with seeder functions (docs/seeding.md:19).
- Key APIs:
  - `#[seeder]`, `#[seeder(default, without_events)]`, `#[seeder(without_events)]` from `laravel::db::seeder` (docs/seeding.md:21-32, docs/seeding.md:183).
  - Seeder shape: `pub async fn name() -> laravel::Result<()>`, no parameters; function name is the CLI name (docs/seeding.md:54).
  - `laravel::model::create!`, `laravel::model::row!`, `Role::upsert(rows, [Role::name], [Role::name])`, `User::factory().count(n).has(User::posts, Post::factory().published().count(5)).create()`, `.insert()`, `.recycle(&users)`, `User::first_or_create(cond, create!(..))` (docs/seeding.md:35, docs/seeding.md:65-67, docs/seeding.md:116-119, docs/seeding.md:159-164, docs/seeding.md:201).
  - `laravel::resolve::<T>().await?` inside seeders (docs/seeding.md:78).
  - Console: `laravel db:seed`, `laravel db:seed <name>`, `--database=<conn>`, `--force` (docs/seeding.md:48, docs/seeding.md:219, docs/seeding.md:252, docs/seeding.md:261).
- Canonical pattern:
  ```rust
  #[seeder(default, without_events)]
  pub async fn database() -> laravel::Result<()> {
      create!(User::factory() {
          name: "Test User",
          email: "test@example.com",
      })
      .await?;

      Ok(())
  }
  ```
  (docs/seeding.md:31-42, comment line omitted; imports at docs/seeding.md:25-28)
- Feature flags / setup:
  - Mount seeders in `src/lib.rs`: `#[path = "../database/seeders/mod.rs"] pub mod seeders;` (docs/seeding.md:87-89); declare modules and `pub use` re-exports in `database/seeders/mod.rs` (docs/seeding.md:95-100).
  - Seeders are auto-discovered from the crate (docs/seeding.md:92).
  - `laravel migrate:fresh --seed` / `--seeder=posts` (`migrate` accepts the same) (docs/seeding.md:242-244).
- Differs from PHP Laravel:
  - Seeders are free `#[seeder]` async functions, not classes with `run()`; call others as plain functions, each runs at most once per `db:seed` run (docs/seeding.md:21, docs/seeding.md:144).
  - `without_events` attribute option mutes model events for the seeder and everything it calls (docs/seeding.md:175).
  - Whole `db:seed` run is one transaction (docs/seeding.md:232).
- Notes:
  - Reusable helper called with different args should be a plain `async fn`, not `#[seeder]` (docs/seeding.md:170).
  - Model hooks still run under `without_events` (docs/seeding.md:191).
  - Default seeder is not idempotent; for production use `first_or_create`, `update_or_create`, `upsert`; include lookup columns in the factory attributes (docs/seeding.md:196-208). Required reference data belongs in a migration (docs/seeding.md:210).
  - MySQL/MariaDB `TRUNCATE`/`CREATE TABLE` implicitly commit (docs/seeding.md:232); wrap in `without_foreign_key_constraints`, PostgreSQL only for `.deferrable()` keys (docs/seeding.md:234).
  - `insert` on the factory writes in bulk rather than per-record `create` (docs/seeding.md:126).
- See also: factories.md, models.md, queries.md, migrations.md, schema.md, console.md, testing.md.

## Redis (`redis.md`)

URL: https://laravel.com/rust/docs/redis

- Purpose: named Redis connections on top of the `redis` crate; typed command helpers, pipelines, transactions, Lua, Pub/Sub (docs/redis.md:19).
- Key APIs:
  - Top-level helpers on `laravel::redis` (default connection): `get`, `set`, `set_ex`, `set_nx`, `del`, `exists`, `expire`, `ttl`, `incr`, `decr`, `hget`, `hset`, `hdel`, `hgetall`, `lpush`, `rpush`, `lpop`, `rpop`, `lrange`, `llen`, `sadd`, `srem`, `smembers`, `sismember`, `zadd`, `zrem`, `zrange`, `zscore` (docs/redis.md:120).
  - `redis::default_connection()?`, `redis::connection(name)?`, trait `laravel::redis::Commands` (e.g. `mget`, `get_del`, `hset`, `expire`) (docs/redis.md:120-129, docs/redis.md:171-179).
  - `laravel::redis::client::AsyncCommands` for custom return types; `redis.command("CLIENT").arg("INFO")` for untyped commands (docs/redis.md:187-200).
  - `.pipeline(|pipe| { pipe.set(..).ignore(); })`, `.transaction(|tx| { tx.incr(..).incr(..); })` (MULTI/EXEC, returns tuple), `.eval(script).key(..).arg(..)` (docs/redis.md:211-217, docs/redis.md:223-227, docs/redis.md:240-252).
  - Pub/Sub: `.publish(channel, value: Serialize)`, `.subscribe(channel | &[..])`, `.psubscribe("users.*")`, `Message` methods `channel()`, `pattern()`, `body()`, `text()`, `json::<T>()` (docs/redis.md:260-300).
  - `.dedicated().await?` for blocking commands (docs/redis.md:314).
  - Config: `laravel::config::redis::{ConnectionConfig, Redis}`, `Redis::from_env(env)`, `redis.add_connection(name, ConnectionConfig::new(url).database(2))`, `ConnectionConfig::cluster([..])`, `.response_timeout(10.seconds())`, `#[config::section]` (docs/redis.md:54-67, docs/redis.md:76, docs/redis.md:87).
  - Runtime: `laravel::redis::RedisManager` (`app.resolve::<RedisManager>().await?.add_connection(..)`), `redis::manager().add_connection(..)`, `.remove_connection(..)` (docs/redis.md:335-345, docs/redis.md:347).
- Canonical pattern:
  ```rust
  use laravel::prelude::*;
  use laravel::redis;

  pub async fn view(Params(id): Params<i64>) -> laravel::Result<Json<isize>> {
      let views = redis::incr(format!("post:{id}:views"), 1).await?;

      Ok(Json(views))
  }
  ```
  (docs/redis.md:101-108)
- Feature flags / setup:
  - Cargo: `laravel-rust = { version = "0.1", features = ["redis"] }`; off by default, without it `laravel::redis` is not compiled; also enables cache/session/queue Redis stores (docs/redis.md:21-28).
  - Env: `REDIS_URL` (default `redis://127.0.0.1:6379`; schemes `redis://`, `rediss://`, `redis+unix:///run/redis.sock`), `REDIS_DB` (default 0, `default` connection), `REDIS_CACHE_DB` (default 1, `cache` connection) (docs/redis.md:35-46).
  - Extra connections: create `src/config/redis.rs` and add `mod redis;` to `src/config/mod.rs` (docs/redis.md:50-74).
  - Defaults: 1 s connect timeout, 5 s response timeout (docs/redis.md:76).
- Differs from PHP Laravel:
  - Helpers are free functions in `laravel::redis` returning concrete Rust types (`Option<String>`, `isize`, `bool`, ...), no facade; missing key gives `None`/empty collection (docs/redis.md:111).
  - Structured values must be serialised by you (e.g. `serde_json`) (docs/redis.md:137).
  - `publish` serialises structs as JSON and strings/numbers as plain text; `subscribe` returns an async stream (docs/redis.md:260, docs/redis.md:275).
  - Connects lazily on the first command (docs/redis.md:182).
- Notes:
  - Queue keys (e.g. `queues:{default}`) and your keys have no application prefix; separate environments sharing a server need distinct `REDIS_DB`/`REDIS_CACHE_DB` (docs/redis.md:78-79).
  - Cluster: database 0 only; multi-key commands and transactions need one hash slot (hash tags like `{user:42}:name`); no Pub/Sub or blocking commands (docs/redis.md:93).
  - Blocking commands and `WATCH` need `.dedicated()`; dedicated connections do not auto-reconnect (docs/redis.md:307, docs/redis.md:319).
  - Pub/Sub subscription reconnects for up to 30 s then ends the stream; messages during reconnect are lost, use a queue for guaranteed delivery (docs/redis.md:302).
  - Lost connections: reads retried once, writes error; `PING` sent if idle over five seconds (docs/redis.md:324-326).
  - Remove dynamic connections with `remove_connection` (docs/redis.md:347). Valkey is compatible (docs/redis.md:33).
- See also: database.md, cache.md, session.md, queues.md, console.md, configuration.md.

# Models

## Database: Models (`models.md`)

URL: https://laravel.com/rust/docs/models

- Purpose: typed ORM over Rust structs annotated `#[model]`: declare, query, create, update, delete, serialize, hook, and observe models.
- Key APIs:
  - `#[model]` on a struct, derives `Clone`, `Debug`, `Serialize` automatically (`docs/models.md:108`); import `laravel::model::{BelongsTo, model}` (`docs/models.md:57`).
  - Model attribute args: `#[model(connection = "..")]`, `#[model(table = "..")]`, `#[model(route_key = "..")]` (`docs/models.md:117-121`, `docs/models.md:127`); `#[key]` on a non-`id` key field, `#[column("is_admin")]` on a field (`docs/models.md:119-120`, `docs/models.md:129-133`).
  - `#[default]` marks a column with a database default so it can be omitted in `create!` (`docs/models.md:81`, `docs/models.md:154`).
  - Key generation by key type: integers by the database, `Uuid` v7, `Ulid`, `String` must be given (`docs/models.md:144-149`).
  - Field types table: ints, floats, `laravel::numeric::Decimal`, `bool`, `String`, `Vec<u8>`, `laravel::time::Timestamp`, `laravel::time::civil::{Date, Time, DateTime}`, `laravel::str::{Uuid, Ulid}`, `std::net::{IpAddr, Ipv4Addr, Ipv6Addr}`, `laravel::db::Json<T>` / `serde_json::Value` / `#[derive(db::Json)]`, `#[derive(Enum)]`, `laravel::db::Vector`, `laravel::crypt::Encrypted<T>`, `laravel::hash::PasswordHash`, `laravel::auth::RememberToken` (`docs/models.md:182-200`).
  - `created_at` / `updated_at` fields (`Timestamp` or `Option<Timestamp>`) are managed automatically; `update`, `increment`, `decrement` also maintain `updated_at` (`docs/models.md:205-207`).
  - `#[derive(Enum)]` with `Clone, Debug, Serialize, Deserialize`, stored by Serde name (`docs/models.md:212`, `docs/models.md:220-225`).
  - `#[derive(db::Json)]` for JSON struct columns (`docs/models.md:248`); `update_values(values! { "preferences->theme": "dark" })` with `laravel::db::values` (`docs/models.md:291-298`); `User::preferences.path("notifications->email")`, `json_contains`, `json_length` (`docs/models.md:301-311`).
  - `#[derive(db::Embed)]` on a struct plus `#[embed]` / `#[embed(prefix = "refunded")]` / `#[embed(prefix = "")]` on the model field; `Order::total.amount.gt(1000)`, `Order::total.eq(&price)` (`docs/models.md:329-341`, `docs/models.md:345`, `docs/models.md:363-378`).
  - Retrieval: `Post::all()`, `Post::query()`, `.get()`, `Post::find(1)` -> `Option<Post>`, `find_or_fail` (404 via `ModelNotFound`), `find_many([1, 2, 3])`, `first_where(cond)`, `.first()`, `.first_or_fail()`, `keys()` on slice/`Vec`, `.pluck(col)` -> `Vec<T>`, `.value(col)` -> `Option<T>` (`docs/models.md:391-476`).
  - Model queries always select all columns; no `select` / `add_select` (`docs/models.md:480-481`).
  - Typed column methods: `eq ne lt le gt ge`, `is_in`, `is_not_in`, `between`, `is_null`, `is_not_null`, `like`, `like_case_sensitive`, `starts_with`, `ends_with`, `contains`, `is_past`, `is_future`, `is_today`, `is_before_today`, `is_after_today`, `asc`, `desc` (`docs/models.md:516-527`); combine with `&`, `|`, `!` (`docs/models.md:503`); `db::raw!("...")` for raw conditions (`docs/models.md:531-538`).
  - Aggregates `count`, `exists`, `sum`, `avg`, `min`, `max` (`docs/models.md:545-560`).
  - Subqueries: `select_column(...)` on a model query, `Post::votes.avg()` (`docs/models.md:566-585`); also `count`, `count_distinct`, `sum`, `avg`, `min`, `max` column aggregates (`docs/models.md:587`).
  - Pagination: `paginate(15)`, `simple_paginate`, `cursor_paginate` (`docs/models.md:598`, `docs/models.md:602`).
  - Scopes: associated fn returning `laravel::db::Condition`, passed to `filter` (`docs/models.md:607-626`); `fn trending(query: Builder<Post>) -> Builder<Post>` chained with `.scope(Post::trending)`, `laravel::db::Builder` (`docs/models.md:645-661`).
  - Chunking: `chunk_by_id(100)`, `lazy_by_id`, `chunk`, `chunk_by_id_desc`, `lazy_by_id_desc`, `cursor`, with `laravel::stream::TryStreamExt` (`docs/models.md:666-680`).
  - Ordering: `order_by`, `latest(col)`, `oldest(col)`, `in_order_of(col, [..])` (`docs/models.md:685-739`).
  - Comparing models: `is`, `is_not` compare primary keys and connections (`docs/models.md:744-758`).
  - Route model binding: handler param `post: Post` resolved from `{post}` (snake case of struct); `route.get("/posts/{post}", posts::show)` (`docs/models.md:763-780`); `request.model::<User>("friend").await?` (`docs/models.md:789`); `{post:slug}` custom key (`docs/models.md:798`); `route!(blog::show, &post)?` and `redirect!(posts::show, &post)` accept a model (`docs/models.md:782-808`).
  - Scoped bindings: `.scope_bindings()` on a route, on `resource!(users::posts)`, or before `group`; `.without_scoped_bindings()` to opt out (`docs/models.md:826-874`).
  - `create!(Post { .. }).await?` (`docs/models.md:879-892`); list form `create!([ .. ])` returns `Vec` (`docs/models.md:1030-1038`); nested related struct literals inserted automatically in one transaction (`docs/models.md:1016-1040`).
  - Fill structs: `#[laravel::input(fills = Post)]`, `Fill`, `..input` / `..&input` spread, `#[fill(column = "nickname")]`, `#[fill(skip)]` (`docs/models.md:903`, `docs/models.md:930-937`); `#[derive(Validate, Fill)] #[fills(Post)]` outside a request (`docs/models.md:974-989`); `Sometimes<T>` from `laravel::validation::Sometimes` (`docs/models.md:1258-1263`).
  - Create builder `Post::create().user(&user).fill(input)` with column setters (`docs/models.md:1045-1062`).
  - `first_or_create(cond, create!(.. ..))`, `update_or_create`, `.found_or_created()` returning `laravel::model::FoundOrCreated::{Created, Found}`, `into_model()` (`docs/models.md:1071-1113`).
  - `insert` with `laravel::model::row!` (single statement, returns row count) (`docs/models.md:1123-1148`); `upsert(rows, [User::email], [User::name])` or tuple for mixed types (`docs/models.md:1154-1172`).
  - `replicate()` spread in `create!`, `.except(..)` (`docs/models.md:1182-1213`).
  - `update!(post { .. })`, `update!(post { views += 1 })`, `post.increment(Post::views, 1)`, `post.decrement(..)` (`docs/models.md:1224-1302`); builder `post.update().fill(&input)` (`docs/models.md:1307-1318`).
  - Bulk `update!(query { .. })` returns affected rows; `.update().col(..)`, `.increment(col, n)` on a query (`docs/models.md:1326-1377`); `update_values(values! {..})` with `laravel::db::{col, values}` (`docs/models.md:1379-1394`).
  - `fresh()` -> `Option<Post>`, `refresh()` (`docs/models.md:1399-1405`).
  - Delete: `post.delete()` (consumes), `Post::destroy([1, 2, 3])`, query `.delete()` (supports `order_by` / `limit`) (`docs/models.md:1410-1447`).
  - Serializing: `#[serde(skip)]`, `#[serde(skip_serializing)]`, `#[serde(rename_all = "camelCase")]`, `skip_serializing_if` (`docs/models.md:1455-1486`).
  - Hooks: `#[model(hooks)]`, trait `laravel::model::Hooks` with `creating(&mut Draft<Self>)`, `updating(&mut self, &Changes<Self>)`, `deleting(&self)`; `Draft::get` / `set`, `Changes::has` (`docs/models.md:1519-1564`).
  - Events: `laravel::model::{Created, Updated, Deleted}` as `Event<Created<User>>`, `event.model`, `event.changes` with `has`, `old`, `new`, `columns` (`docs/models.md:1569-1610`); `#[listener]`, `#[listener(at_dispatch)]`, `#[listener(queued)]` (`docs/models.md:1578`, `docs/models.md:1588`, `docs/models.md:1610`).
  - Muting: `.quietly()`, `delete_quietly()`, `laravel::model::without_events(async { .. })` (`docs/models.md:1615-1635`).
- Canonical pattern:

  ```rust
  // docs/models.md:62-78
  #[model]
  pub struct Post {
      pub id: i64,
      pub user_id: i64,
      pub title: String,
      pub body: Option<String>,
      #[default]
      pub votes: i64,
      #[default]
      pub views: i64,
      pub published_at: Option<Timestamp>,
      pub created_at: Timestamp,
      pub updated_at: Timestamp,

      #[belongs_to]
      pub user: BelongsTo<User>,
  }
  ```

  ```rust
  // docs/models.md:91-95, 888, 1243
  let posts = Post::query()
      .filter(Post::votes.gt(100) & Post::published_at.is_not_null())
      .order_by(Post::published_at.desc())
      .get()
      .await?;
  let post = create!(Post { title: "My first post", user: &user }).await?;
  update!(post { published_at: laravel::now(), ..input }).await?;
  ```
- Feature flags / setup: none stated on this page beyond a configured database connection (`database.md#configuration`) and a migration for the table; models live in `src/models/`, one file per model (`docs/models.md:53`). Column kinds `Vector` (`pgvector` / MariaDB) noted at `docs/models.md:197`.
- Differs from PHP Laravel:
  - Typed column constants (`Post::votes`) instead of string column names; wrong value type fails at compile time (`docs/models.md:101`, `docs/models.md:486`).
  - Writes go through macros `create!` / `update!` rather than `save`/mass assignment; mass assignment is replaced by explicit fill structs (`docs/models.md:51`, `docs/models.md:901-930`).
  - Nullable columns are `Option<T>`; relationships are typed wrapper fields (`docs/models.md:106`, `docs/models.md:76-77`).
  - Missing required column in `create!` is a compile error (`docs/models.md:1005-1008`).
  - `delete` consumes the model by value (`docs/models.md:1410`).
  - Model queries expose no `select` / `add_select` (`docs/models.md:480-481`).
  - Scopes are plain associated functions, not magic methods (`docs/models.md:607`).
  - Hooks are a trait (`Hooks`) with a `Draft` for inserts, not observers (`docs/models.md:1519-1564`).
- Notes:
  - Bulk query writes, `insert`, `upsert`, `update_values` skip hooks and events; `insert`/`upsert` also create no nested related models (`docs/models.md:1177`, `docs/models.md:1360`, `docs/models.md:1640-1648`).
  - A struct field cannot reuse generated names such as `query`, `find`, `create`, `update`, `delete`; use `#[column("..")]` (`docs/models.md:137`).
  - Inline struct literals inside `create!` (JSON / `Embed` fields) must be wrapped in parentheses or passed as a variable (`docs/models.md:264`, `docs/models.md:347`).
  - `PasswordHash`, `RememberToken`, `Encrypted<T>` do not implement `Serialize`; `#[model]` rejects them unless `#[serde(skip)]` (`docs/models.md:1479`).
  - Inside a transaction, model event listeners wait for commit and are skipped on rollback (`docs/models.md:1588`); queued listeners cannot subscribe to `Deleted` (`docs/models.md:1610`).
  - Auto-increment keys continue across tests; do not assert hard-coded IDs (`docs/models.md:1674`).
  - Some long lines of the page were read truncated at the display width; the code blocks were read in full.
- See also: `queries.md`, `database.md`, `migrations.md`, `model-relationships.md`, `factories.md`, `pagination.md`, `validation.md`, `events.md`, `encryption.md`, `hashing.md`, `schema.md`, `routing.md`, `testing.md`, `cache.md`, `queues.md`.

## Database: Model Relationships (`model-relationships.md`)

URL: https://laravel.com/rust/docs/model-relationships

- Purpose: declare, query, eager-load, aggregate, write, and serialize relationships between models, including join-row models and polymorphic relationships.
- Key APIs:
  - Wrapper types in `laravel::model`: `BelongsTo<T>`, `HasMany<T>`, `HasOne<Option<T>>`, `BelongsToMany<T>` / `BelongsToMany<T, JoinRow>`, `HasManyThrough<T>`, `HasOneThrough<Option<T>>`, `MorphTo<T>`, `MorphOne<Option<T>>`, `MorphMany<T>`, `MorphToMany<T, Join>`, `MorphedByMany<T>`, `MorphType<E>`, `MorphKey<E>`, `Joined<T, J>` (`docs/model-relationships.md:45`, `docs/model-relationships.md:118-122`, `docs/model-relationships.md:289`, `docs/model-relationships.md:1384`, `docs/model-relationships.md:1426`, `docs/model-relationships.md:1685`, `docs/model-relationships.md:1090`, `docs/model-relationships.md:330`, `docs/model-relationships.md:1729`).
  - Attributes: `#[has_many]`, `#[has_one]`, `#[belongs_to]`, `#[belongs_to_many]`, `#[has_many_through(A::rel, B::rel)]`, `#[has_one_through(..)]`, `#[morph_to]`, `#[morph_many(Child::rel)]`, `#[morph_one(Child::rel)]`, `#[morph_to_many(Join::field)]`, `#[morphed_by_many(Join::field)]` (`docs/model-relationships.md:96-114`, `docs/model-relationships.md:300`, `docs/model-relationships.md:329`, `docs/model-relationships.md:1404`, `docs/model-relationships.md:1435-1437`, `docs/model-relationships.md:1708`, `docs/model-relationships.md:1728`).
  - Attribute args: `foreign_key`, `local_key` (`docs/model-relationships.md:128`); `foreign_key`, `owner_key` (`docs/model-relationships.md:160`); `table`, `foreign_join_key`, `related_join_key` (`docs/model-relationships.md:219-223`); `filter = <Condition>` on every relationship attribute except `#[morph_to]` (`docs/model-relationships.md:374`, `docs/model-relationships.md:391`).
  - Has one of many: `#[has_one(latest_of_many)]`, `oldest_of_many`, `latest_of_many = Order::placed_at`, `#[has_one(of_many(Order::price, max))]` / `min`; also on `#[morph_one]` and `#[has_one_through]` (`docs/model-relationships.md:245`, `docs/model-relationships.md:255`, `docs/model-relationships.md:262`, `docs/model-relationships.md:266`, `docs/model-relationships.md:336-341`).
  - Querying: `user.posts()` returns `db::Builder<Post>`; on belongs-to-many returns `model::ManyToMany` (call `.query()` before extra clauses) (`docs/model-relationships.md:454`, `docs/model-relationships.md:485-490`).
  - Existence filters: `has`, `has_where`, `doesnt_have`, `doesnt_have_where`, `User::posts.exists()`, `exists_where(cond)` (`docs/model-relationships.md:496-543`).
  - Count filters: `User::posts.count().ge(3)`, `count_where(cond)`, `order_by(User::posts.count().desc())`; supports `eq ne lt le gt ge between` (`docs/model-relationships.md:557-595`).
  - Eager loading: `with(Post::user)`, tuple `with((Post::user, Post::comments))`, nested `User::posts.with((Post::comments, Post::tags))`, constrained `User::posts.query(|posts| ..)` (`docs/model-relationships.md:605-651`); `limit`/`offset` apply per parent (`docs/model-relationships.md:654`).
  - Aggregates: `with_count`, `with_sum`, `with_max`, `with_min`, `with_avg`, `with_exists`; read with `post.comments.count()`, `user.posts.sum(Post::votes)`, `.max(..)`, `.exists()` (`docs/model-relationships.md:686-747`); return types table (`docs/model-relationships.md:730-734`).
  - Loading into held models: `load`, `load_missing`, `load_count`, `load_exists`, `load_sum`, `load_max`, `load_min`, `load_avg` on a model, `Vec`, or relationship field (`docs/model-relationships.md:764-831`).
  - Reading: loaded fields deref to the value; `is_loaded()`, `try_loaded()` -> `Option<&T>`; unloaded access panics (`docs/model-relationships.md:838-866`).
  - Creating: `create!(post.comments() { .. })`, list form, `post.comments().create()` builder, `create_many([..])`, `create!(post.tags() { name: "Rust" })` (`docs/model-relationships.md:876-925`); reassign parent with `update!(post { user: &user })` (`docs/model-relationships.md:948`).
  - Join rows on belongs-to-many: `attach`, `detach`, `sync`, `toggle`, `update_join_row`; `model::SyncChanges` with `attached`, `detached`, `updated`; extra columns via `db::values!` pairs (`docs/model-relationships.md:961-1031`).
  - `#[join_row(table = "role_user")]` from `laravel::model::join_row`; `model::Joined<Role, Membership>` with `.join`; `joined()` + `.query(..)` + `get`/`first`/`paginate`/`simple_paginate`/`cursor`, `find`, `find_or_fail`; `joined!(Membership { .. })` from `laravel::model::joined`; `Membership::values()` builder with `.fill(input)` (`docs/model-relationships.md:1043-1052`, `docs/model-relationships.md:1090`, `docs/model-relationships.md:1121-1141`, `docs/model-relationships.md:1228-1247`, `docs/model-relationships.md:1327-1337`).
  - Polymorphic: `#[morph] pub enum Commentable { Post(Post), Video(Video) }`, `#[model(morph = "clip")]`, schema `table.morphs("commentable")` / `uuid_morphs` / `ulid_morphs` / `nullable_` variants (`docs/model-relationships.md:1369-1375`, `docs/model-relationships.md:1389-1414`).
  - Polymorphic loading/filtering: `morph_with(..)`, `query::<T>(|q| ..)`, `of::<Post>()`, `exists_where`, `Comment::commentable.is(&post)`, `MorphType::of::<Video>()`, `comment.commentable().first()` (`docs/model-relationships.md:1503-1546`, `docs/model-relationships.md:1559-1603`).
  - Serialization: `without_relations()`; aggregate keys `posts_count`, `posts_sum_votes`, `posts_max_published_at`, `_exists`; join rows nested under `join`; `MorphKey` serialises as `{ "type", "id" }` (`docs/model-relationships.md:1811`, `docs/model-relationships.md:1833`, `docs/model-relationships.md:1845-1925`).
- Canonical pattern:

  ```rust
  // docs/model-relationships.md:50-65
  #[model]
  pub struct Post {
      pub id: i64,
      pub user_id: i64,
      pub title: String,
      #[default]
      pub votes: i64,
      pub published_at: Option<Timestamp>,
      pub created_at: Timestamp,
      pub updated_at: Timestamp,

      #[belongs_to]
      pub user: BelongsTo<User>,
      #[has_many]
      pub comments: HasMany<Comment>,
  }
  ```

  ```rust
  // docs/model-relationships.md:77-80
  let post = Post::query()
      .with((Post::user, Post::comments))
      .find_or_fail(id)
      .await?;
  ```
- Feature flags / setup: none stated. Join tables need a migration with a unique index on the key pair, e.g. `table.foreign_id("post_id").constrained().cascade_on_delete(); table.unique(["post_id", "tag_id"]);` (`docs/model-relationships.md:200-213`). Defaults: foreign key = parent snake name + `_id`; join table = both snake names alphabetical (`post_tag`) (`docs/model-relationships.md:96`, `docs/model-relationships.md:196`).
- Differs from PHP Laravel:
  - Relationships are never lazy-loaded; load up front with `with` or query via `post.comments()`; accessing an unloaded one panics (`docs/model-relationships.md:86`, `docs/model-relationships.md:851-855`).
  - Optionality is in the type: `HasOne<Option<T>>`, `BelongsTo<Option<T>>`, `MorphTo<Option<T>>` (`docs/model-relationships.md:118`, `docs/model-relationships.md:155`, `docs/model-relationships.md:1409`).
  - Descriptors are typed constants (`User::posts`) passed to `with` / `has`, not strings (`docs/model-relationships.md:605`, `docs/model-relationships.md:502`).
  - Join-row columns are a typed `#[join_row]` struct read through `.join` instead of `pivot` (`docs/model-relationships.md:1039`, `docs/model-relationships.md:1090`).
  - Polymorphic parents are a closed `#[morph]` enum, not arbitrary class names (`docs/model-relationships.md:1420`).
  - Through relationships are read-only (`docs/model-relationships.md:354`).
- Notes:
  - `with_count` does not mark the relationship loaded, so `load_missing` still loads it (`docs/model-relationships.md:833`).
  - Reading an aggregate that was not requested panics naming the call to add (`docs/model-relationships.md:869`).
  - `#[morph_to]` cannot be passed to `with_count` (compile error); use `has` (`docs/model-relationships.md:1549`).
  - Through relationships cannot use has-one-of-many relationships as a step; put `latest_of_many` on `#[has_one_through]` instead (`docs/model-relationships.md:322`, `docs/model-relationships.md:333`).
  - Non-`eq` filters are not auto-populated on create through a filtered relationship (`docs/model-relationships.md:416`).
  - Factory-created `MorphToMany<Tag, Tagging>` tags are not hydrated automatically (see factories page) (`docs/factories.md:407`).
  - Some long lines of the page were read truncated at the display width; code blocks were read in full.
- See also: `models.md` (`#scopes`, `#fill-structs`, `#nested-models`, `#serializing-models`, `#updating-only-the-fields-a-request-sends`, `#creating-related-models-together`), `queries.md`, `migrations.md`, `factories.md`, `database.md#transactions`.

## Database: Model Factories (`factories.md`)

URL: https://laravel.com/rust/docs/factories

- Purpose: define default records per model for tests and seeders, with states, sequences, relationships, and fake data.
- Key APIs:
  - `#[factory(User)] pub struct UserFactory;` generates `User::factory()`; `fn definition(fake: &mut Faker) -> impl IntoCreate<User>` returns a `create!` expression; imports `laravel::model::{Faker, IntoCreate, create, factory, model}` (`docs/factories.md:47`, `docs/factories.md:65-76`, `docs/factories.md:84`).
  - Re-export from `src/models/mod.rs`: `pub use user::{User, UserFactory};` (`docs/factories.md:96-102`).
  - States: `self.state(|post, fake| post.published_at(laravel::now()))`, closure runs once per row; inline `Post::factory().state(|post, _| ..)` (`docs/factories.md:143-176`).
  - `create()`, `count(n)` (transitions to `Many<User>`), `.quietly()` (`docs/factories.md:183-201`); `count` supports `state`, `sequence`, relationship helpers but not custom factory methods (`docs/factories.md:195`).
  - Overrides: `create!(User::factory() { name: "Taylor" })`, chained setters after `create()` (`.name("Abigail")`), list form `create!([User::factory() { .. }, ..])` (`docs/factories.md:211-246`).
  - `sequence(|user, _, index| ..)` (`docs/factories.md:255-261`).
  - Relationships: `has(User::posts, Post::factory().count(3))`, `for_(Post::user, &user)` (model or factory; also `#[morph_to]`), `has(Post::tags, ..)` with tuples `(factory, db::values! { .. })`, `(&tags, |index: usize| db::values! { .. })`, `(Role::factory(), joined!(Membership { .. }))` (`docs/factories.md:273-402`).
  - `recycle(&user)` (also a slice `&users`; also on `create!` overrides) (`docs/factories.md:417-431`).
  - `after_creating(|user| async move { .. })` (`docs/factories.md:445-456`).
  - `insert()` for batched multi-row inserts, returns `()` (`docs/factories.md:465-476`).
  - `Faker` methods table: `name`, `first_name`, `last_name`, `user_name`, `email`, `word`, `words(5)`, `slug`, `sentence`, `paragraph`, `paragraphs(3)`, `number(1..=100)`, `decimal(1..=999, 2)`, `float(0.0..=5.0)`, `boolean(25)`, `pick(&[..])`, `past`, `future`, `between`, `past_date`, `future_date`, `date_between`, `company`, `street_address`, `city`, `state`, `postal_code`, `country`, `country_code`, `phone_number`, `url`, `ipv4`, `ipv6`, `uuid`, `ulid`, `alphanumeric(10)` (`docs/factories.md:486-498`).
  - `fake.unique()` (`docs/factories.md:503-511`); `laravel::model::Faker::seed(42)` (`docs/factories.md:527-530`).
- Canonical pattern:

  ```rust
  // docs/factories.md:65-81
  #[factory(User)]
  pub struct UserFactory;

  impl UserFactory {
      fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
          create!(User {
              name: fake.name(),
              email: fake.unique().email(),
              email_verified_at: laravel::now(),
              password: "password",
          })
      }

      pub fn unverified(self) -> Self {
          self.state(|user, _| user.email_verified_at(None::<Timestamp>))
      }
  }
  ```

  ```rust
  // docs/factories.md:34-38
  let posts = Post::factory()
      .count(3)
      .for_(Post::user, &user)
      .create()
      .await?;
  ```
- Feature flags / setup: none stated. Seeder-wide muting is `#[seeder(without_events)]` (see `seeding.md#muting-model-events`) (`docs/factories.md:204`).
- Differs from PHP Laravel:
  - Factory is a unit struct with `#[factory(Model)]` and a `definition` returning a `create!` expression, not an array (`docs/factories.md:65-76`).
  - A definition must supply every required column, checked at compile time (`docs/factories.md:112`).
  - The factory lives next to the model, not in `database/factories` (`docs/factories.md:94`, `docs/factories.md:105`).
  - Relationship helpers are `has` / `for_` taking typed relationship descriptors; wrong factory type fails to compile (`docs/factories.md:296`, `docs/factories.md:346`).
  - Each `create()` runs in a single transaction (`docs/factories.md:86`).
- Notes:
  - Call custom state methods before `count`; `User::factory().count(3).unverified()` will not compile (`docs/factories.md:195`).
  - `insert()` skips hooks, events, and `after_creating`; it cannot create nested parents, so supply them via `recycle`, `for_`, or explicit keys, else it errors (`docs/factories.md:479`).
  - `unique().number(..)` and `unique().alphanumeric(..)` cannot append a suffix and panic when the range is nearly exhausted; `unique()` tracks only in-memory values (`docs/factories.md:513`).
  - Typed join-row relationships and `MorphToMany<Tag, Tagging>` are not re-queried after insert; call `load(..)` before reading join fields (`docs/factories.md:405`, `docs/factories.md:407`).
  - Plain-text `PasswordHash` values in factories cache the bcrypt hash per application (`docs/factories.md:518`).
  - `#[laravel::test]` seeds the faker from the test name (`docs/factories.md:523`).
  - Some long lines of the page were read truncated at the display width; code blocks were read in full.
- See also: `models.md`, `model-relationships.md`, `seeding.md#muting-model-events`, `testing.md#database-assertions`.

## Search (`search.md`)

URL: https://laravel.com/rust/docs/search

- Purpose: full-text and semantic search over models, with the `database`, Meilisearch, Typesense, and Turbopuffer engines, index syncing, and custom engines.
- Key APIs:
  - `#[model(searchable)]` plus `impl Searchable for Post {}` (`laravel::search::Searchable`); all trait methods have defaults (`docs/search.md:40-54`, `docs/search.md:173`).
  - Field marks: `#[search]` / `#[search(text)]`, `#[search(weight = 3)]`, `#[search(filterable)]`, `#[search(sortable)]`, `#[search(text, filterable)]`, database-only `#[search(prefix)]`, `#[search(full_text)]` (`docs/search.md:229-234`, `docs/search.md:223`, `docs/search.md:248-249`).
  - Index name: `#[model(searchable(index = "articles"))]` (`docs/search.md:296`).
  - `Searchable::indexed(query: Builder<Self>) -> Builder<Self>` narrows searchable rows (`docs/search.md:311-315`); `Relation` trait from `laravel::model::Relation` needed for `Post::comments.exists()` (`docs/search.md:322-328`).
  - Search: `Post::search(terms)` returns `laravel::search::Query<Post>`; `.get()`, `.first()` -> `Option<Post>`, `.limit(5)`, `.keys()`, `.filter(..)`, `.order_by`, `.latest`, `.oldest`, `.when_some(opt, |query, v| ..)`, `.when(bool, |search| ..)`, `.with(Post::author)`, `.paginate(15)`, `.simple_paginate` (`docs/search.md:60-64`, `docs/search.md:360-364`, `docs/search.md:372-378`, `docs/search.md:421`, `docs/search.md:431`, `docs/search.md:454`, `docs/search.md:483`, `docs/search.md:490`).
  - Filters: `eq ne lt le gt ge is_in is_not_in` only (`docs/search.md:433`).
  - Engine options: `.options(json!({ .. }))`, `.raw()` -> `serde_json::Value` (`docs/search.md:495-517`).
  - Semantic: `#[model(searchable(embedding(dimensions = 1536)))]`, `.semantic()`, `.min_similarity(0.5)`, `.hybrid()`, `.weights(1.0, 2.0)` (`docs/search.md:560`, `docs/search.md:638-652`, `docs/search.md:667-675`).
  - Embedder: `app.search().embed_with(|texts: Vec<String>| async move { Ok(Vec::<Vector>::new()) })` in `src/app.rs`, `laravel::db::Vector` (`docs/search.md:597-609`); `table.vector("embedding", 1536).nullable()` with optional `.index()` (`docs/search.md:583`, `docs/search.md:589`); `Searchable::embedding_input(&self) -> Option<String>` (`docs/search.md:624-626`).
  - Sync control: `Searchable::needs_reindex(&self, changes: &Changes<Self>) -> bool` (`docs/search.md:769-771`); `laravel::search::sync(query | &post | &list)` (`docs/search.md:824-839`); `laravel::search::without_syncing(async || { .. })` (`docs/search.md:850-854`).
  - Config section: `laravel::config::search::Search { debounce_for, max_wait, .. }` with `Search::from_env(env)` and `#[config::section]` (`docs/search.md:796-807`).
  - Custom engine: trait `laravel::search::Engine` with `upsert`, `delete`, `search`, `flush`, `sync_index`, `delete_index`; types `Document`, `Hits`, `Index`, `Search`; `EngineConfig::custom("algolia").settings(settings)`; `app.search().extend("algolia", async |_app, definition| ..)`, `definition.settings::<T>()` (`docs/search.md:890-971`).
- Canonical pattern:

  ```rust
  // docs/search.md:40-54
  #[model(searchable)]
  pub struct Post {
      pub id: i64,
      #[search]
      pub title: String,
      #[search(full_text)]
      pub body: String,
      #[search(filterable)]
      pub published: bool,
      #[search(filterable, sortable)]
      pub created_at: Timestamp,
      pub updated_at: Timestamp,
  }

  impl Searchable for Post {}
  ```

  ```rust
  // docs/search.md:60-64
  let posts = Post::search(terms)
      .filter(Post::published.eq(true))
      .limit(15)
      .get()
      .await?;
  ```
- Feature flags / setup:
  - Cargo: `laravel-rust = { version = "1", features = ["database-postgres", "search"] }` (`docs/search.md:76-79`).
  - Env vars: `SEARCH_ENGINE` (`database` default; `meilisearch`, `typesense`, `turbopuffer`, `discard`), `SEARCH_QUEUE` (default `false`), `SEARCH_PREFIX` (`docs/search.md:83-87`).
  - Meilisearch: `MEILISEARCH_HOST` (default `http://localhost:7700`), `MEILISEARCH_KEY` (`docs/search.md:101-107`). Typesense: `TYPESENSE_HOST`, `TYPESENSE_PORT` (8108), `TYPESENSE_PROTOCOL` (http), `TYPESENSE_API_KEY` (`docs/search.md:114-122`). Turbopuffer: `TURBOPUFFER_API_KEY`, `TURBOPUFFER_REGION` (default `gcp-us-central1`) (`docs/search.md:130-132`).
  - Engine-side embedding: `TYPESENSE_EMBEDDING_MODEL`, `TURBOPUFFER_EMBEDDING_MODEL`, `MEILISEARCH_EMBEDDING_SOURCE` (`huggingFace` / `openAi`), `MEILISEARCH_EMBEDDING_MODEL`, `MEILISEARCH_EMBEDDING_API_KEY`, `MEILISEARCH_EMBEDDER` (`docs/search.md:713`, `docs/search.md:722`, `docs/search.md:733-740`, `docs/search.md:750`).
  - Console commands: `laravel search:index [Model]`, `laravel search:delete-index <Model|index>`, `laravel search:import <Model> [--fresh]`, `laravel search:flush <Model>` (`docs/search.md:141`, `docs/search.md:156`, `docs/search.md:164-165`, `docs/search.md:872`, `docs/search.md:878-879`).
  - `full_text` needs a full-text index on PostgreSQL/MySQL/MariaDB: `table.full_text(["body"])` (`docs/search.md:271-276`). `database` embeddings need pgvector or MariaDB 11.7+ (`docs/search.md:575`).
  - Testing: `SEARCH_ENGINE=database` pinned in `src/testing.rs`; `("SEARCH_ENGINE", "discard")` via `with_envs` (`docs/search.md:980`, `docs/search.md:1006-1009`).
- Differs from PHP Laravel:
  - Search is an optional Cargo feature and uses marks on struct fields (`#[search(..)]`) rather than `toSearchableArray` (`docs/search.md:74`, `docs/search.md:195`).
  - Default engine is `database`, with no separate index (`docs/search.md:67`).
  - `Post::search` returns a typed `Query<Post>`; filters are typed columns restricted to `filterable` fields (`docs/search.md:369`, `docs/search.md:443`).
  - Embeddings are first-class (`semantic`, `hybrid`) with a user-registered `embed_with` function (`docs/search.md:595`, `docs/search.md:638`, `docs/search.md:667`).
  - Compound conditions (`&`, `|`, `!`) and SQL-only conditions are not supported in search filters (`docs/search.md:445`).
- Notes:
  - `database` engine: `options` and `raw` fail (`docs/search.md:495`); `weight` ignored (`docs/search.md:246`).
  - Turbopuffer: no sort with search terms, no `min_similarity` (`docs/search.md:288`, `docs/search.md:655`). Typesense: primary key stored as text, no `lt/le/gt/ge` filter or sort on it (`docs/search.md:283`).
  - Meilisearch writes are asynchronous; needs `search:index` before filter/sort/embedders (`docs/search.md:146`, `docs/search.md:758`).
  - Typesense and Turbopuffer cannot change a field's type; rebuild with `search:delete-index`, `search:index`, `search:import` (`docs/search.md:151`).
  - `semantic()` or `hybrid()` with blank terms fails; semantic with `order_by`/`latest`/`oldest` fails (`docs/search.md:659`).
  - Passing a native `filter` or `limit` in `options` replaces Laravel's values, including tenant filters (`docs/search.md:528-530`).
  - Sync errors are reported, not raised; the database write still succeeds (`docs/search.md:775`). Bulk queries, `insert`, `upsert` do not sync automatically (`docs/search.md:813`). Writes inside a transaction do not sync under `without_syncing` (`docs/search.md:857`).
  - Queued syncs are debounced (5 seconds wait, 1 minute max) and retry up to 10 times (`docs/search.md:788`).
  - Custom-engine example uses `todo!()` placeholders (`docs/search.md:904`).
  - On MySQL/MariaDB, `full_text` matches are invisible inside uncommitted test transactions; test on PostgreSQL (`docs/search.md:1054-1055`).
  - Some long lines of the page were read truncated at the display width; code blocks were read in full.
- See also: `models.md`, `model-relationships.md#eager-loading`, `pagination.md`, `queues.md`, `cache.md`, `schema.md#creating-indexes`, `schema.md#vector-columns`, `configuration.md#config-files`, `errors.md#reporting-errors`, `testing.md#refreshing-the-database`, `packages.md#service-providers`, `requests.md`.

# Security, Communication, Utilities, Testing

## Authentication (`authentication.md`)

URL: https://laravel.com/rust/docs/authentication

- Purpose: session guard plus user provider, login/logout, remember-me, route protection, stateless request guards.
- Key APIs:
  - `#[derive(Authenticatable)]` on a `#[model]` struct; reads `id`, `password`, `remember_token` fields; `#[auth(username)]` marks an alternate login column (`docs/authentication.md:41`, `:67`).
  - `laravel::auth::{Authenticatable, RememberToken}`, `laravel::hash::PasswordHash`, `laravel::time::Timestamp` (`docs/authentication.md:44-47`); `PasswordHash` and `RememberToken` are not `Serialize`, so fields need `#[serde(skip)]` (`:65`).
  - `table.remember_token()` migration column helper (`docs/authentication.md:79`).
  - `Application::configure().with_auth(|auth, _| { auth.session::<model::Users<User>>(); })`: session guard registration; one session guard per app (`docs/authentication.md:95-103`).
  - `#[laravel::auth::page(login|home|reset_password|verification_notice|verify_email)]`: marks handlers for core auth pages (`docs/authentication.md:108-127`).
  - `Auth<User>` extractor: `attempt(&email, &password).remember(bool).await?` (`:157`), `validate(..) -> Option<User>` (`:260`, `:270`), `login(&user)` with `.remember(true)` (`:247`, `:253`, `:280`), `logout()` (`:394`), `update_password(&pw)` (`:435`, `:466`), `user() -> Option<User>` (`:302`), `check() -> bool`, `id() -> Option<Id>` (`:315-322`).
  - `Authenticated<User>` extractor, derefs to model; redirects guests to login, 401 for JSON (`docs/authentication.md:289`, `:300`).
  - `request.user().await?` (typed `Option<User>`) and `request.authenticated().await?` (`docs/authentication.md:327-343`); user cached per request (`:345`).
  - `Redirect::intended(dashboard::show, ())` (`docs/authentication.md:159`, `:167`).
  - `laravel::hash::Password` form field type (`docs/authentication.md:141`, `:163`).
  - `laravel::validation::invalid!(email => "...")` (`docs/authentication.md:267`, `:273`).
  - `laravel::rate_limit::{self, Limit}`: `Limit::per_minute(5)`, `rate_limit::check(&key, limit).await??`, `rate_limit::hit`, `rate_limit::clear`; `ValidRequest<Login>` with `login.request().ip()` (`docs/authentication.md:177-197`).
  - Middleware: `laravel::auth::Authenticate` (`:353-357`), `RedirectIfAuthenticated` (`:375-377`), `Authenticate::via::<ApiTokens>()` (`:512`).
  - `laravel::auth::RequestGuard` trait: `type User`, `async fn user(&self, request: &Request) -> laravel::Result<Option<User>>`; implemented on a `#[singleton]` struct; `request.bearer_token()` (`docs/authentication.md:482-504`).
  - `inertia.clear_history()` and `config.encrypt_history(true)` in `inertia::Middleware::configure` (`docs/authentication.md:396`, `:405-410`).
  - Testing: `acting_as(&user)`, `assert_authenticated`, `assert_authenticated_as(&user)`, `assert_guest`, `with_cookies_from(&response)` (`docs/authentication.md:544`, `:572`, `:583`).
- Canonical pattern (`docs/authentication.md:156-160`):
  ```rust
  pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
      auth.attempt(&form.email, &form.password).remember(form.remember).await?;

      Ok(Redirect::intended(dashboard::show, ()))
  }
  ```
- Feature flags / setup: `BCRYPT_ROUNDS` env var raises work factor, `attempt` rehashes on next login (`docs/authentication.md:169`); `users` table needs `password` and nullable `remember_token` columns (`:69`); `cargo add sha2 hex` for the token-hash example (`:479`); guard registered in `src/app.rs` (`:88`).
- Differs from PHP Laravel:
  - Typed `User` model with derive and `Auth<User>` extractor instead of the `Auth` facade (`docs/authentication.md:41`, `:137`).
  - Only one session guard, for one user type (`docs/authentication.md:103`).
  - Pages marked by attribute so Laravel knows login/reset/verification routes (`docs/authentication.md:108`).
  - `attempt` failure is a validation error (422 for JSON) on `email` or the `#[auth(username)]` field (`docs/authentication.md:165`).
  - Remember cookie is encrypted, lasts 400 days (`docs/authentication.md:211`).
  - Password change invalidates other sessions via signed password-hash fingerprint (`docs/authentication.md:441`, `:472`).
  - Stateless auth via `RequestGuard` trait; `login`, `attempt`, `logout`, `update_password` return a server error on session-less routes (`docs/authentication.md:527`).
- Notes: PostgreSQL and SQLite compare text case-sensitively, so use `#[transform(lowercase)]` on email (`docs/authentication.md:255`); a hidden/blocked-account check must be done in middleware or during login (`:101`); no other caveats.
- See also: session.md, passwords.md, verification.md, social-login.md, authorization.md, models.md, middleware.md, rate-limiting.md, hashing.md, validation.md, inertia.md, container.md.

## Authorization (`authorization.md`)

URL: https://laravel.com/rust/docs/authorization

- Purpose: policies as structs whose methods are abilities, checked with compile-time-verified method references.
- Key APIs:
  - `#[policy]` on an `impl` block (`laravel::auth::policy`); every function in the block is an ability, helpers go in a separate non-`#[policy]` `impl` (`docs/authorization.md:34`, `:39`, `:82-101`).
  - Usual ability names: `view_any`, `view`, `create`, `update`, `delete`, `restore`, `force_delete` (`docs/authorization.md:80`).
  - `laravel::auth::Access`: `Access::allow()`, `Access::deny("msg")`, `Access::deny_as_not_found()` (404), `Access::deny_with_status(401)` (`docs/authorization.md:106-142`). `false` denies with 403 "This action is unauthorized." (`:106`).
  - Ability signatures: `fn(user: &User, post: &Post) -> bool` (`:47`), user-only `fn create(user: &User)` (`:152`), guests `Option<&User>` (`:185`), up to three extra args (`:342`, `:351`), `async fn ... -> laravel::Result<Access>` (`:246`).
  - `fn before(user: &User) -> Option<bool>` or `fn before(user: &User, ability: &str) -> Option<bool>` (`docs/authorization.md:201`, `:222`).
  - `Authorizable` trait (in prelude, auto-implemented for `Authenticatable` models): `authorize(Policy::method, arg).await?` and `can(...).await? -> bool`; callable on `Authenticated<User>`, `Auth<User>`, `Request` (`docs/authorization.md:282`, `:291`, `:299`, `:325`, `:331`).
  - Pass `()` for no-argument abilities and a tuple `(&post, &category)` for two or three args (`docs/authorization.md:305`, `:362`).
  - `impl Authorizable for Team {}` to authorize non-user types (`docs/authorization.md:397-404`).
  - Form authorization: `#[validate(authorize(PostPolicy::update, route("post")))]`, `#[validate(authorize(PostPolicy::create))]`, `authorize(PostPolicy::move_to, route("post"), route("category"))` (`docs/authorization.md:377`, `:392`).
  - Frontend sharing: `data!` with `view("posts.show", data! { post, can })` (`:446-451`); `json!` props with `inertia::render` (`:482-487`); `request.can(PostPolicy::create, ())` in `inertia::Middleware::share` (`:509`); `laravel::view::share` (`:463`).
  - Testing: `assert_forbidden()`, `assert_json_path("message", ..)`, `assert_redirect()` (`docs/authorization.md:550-557`).
- Canonical pattern (`docs/authorization.md:45-54` and `:282`):
  ```rust
  #[policy]
  impl PostPolicy {
      pub fn update(user: &User, post: &Post) -> bool {
          user.id == post.user_id
      }
  }
  ```
  ```rust
  user.authorize(PostPolicy::update, &post).await?;
  ```
- Feature flags / setup: none. Policies live in `src/policies/` (declare `pub mod policies;` in `src/lib.rs`) or alongside the model and re-exported from `src/models/mod.rs` (`docs/authorization.md:57-78`).
- Differs from PHP Laravel:
  - Policy method passed as a value (`PostPolicy::update`), so misspelled names or model-type mismatches fail at compile time (`docs/authorization.md:25-29`).
  - Methods taking `&User` auto-deny guests without running; `Option<&User>` opts in (`docs/authorization.md:180`).
  - Policy `before` receives `&User` and is skipped for guests (`docs/authorization.md:215`).
  - An `Err` from an async policy is a 500, not a denial (`docs/authorization.md:262`).
- Notes: a policy method can take at most three extra arguments (`docs/authorization.md:342`); hidden UI buttons do not protect endpoints (`:517`); policy methods are plain functions, so unit tests may call them directly, `before` included (`:563`).
- See also: authentication.md, models.md (route model binding), validation.md (authorizing the request), prelude.md, structure.md, views.md, inertia.md.

## Email Verification (`verification.md`)

URL: https://laravel.com/rust/docs/verification

- Purpose: signed verification links by mail, verification handler, and middleware gating routes on a verified email.
- Key APIs:
  - `#[derive(Authenticatable, MustVerifyEmail)]` on `User`; reads `email` and `email_verified_at` (`docs/verification.md:22`, `:30`).
  - `impl From<&User> for Address` using `Address::new(&user.email).with_name(&user.name)` so `mail::to(&user)` works (`docs/verification.md:39-49`).
  - `EmailVerification<User>` extractor: `send_link(&user).await?` (`:121`), `verify().await?` (`:172`), `url(&user)?` (`:299`).
  - `user.has_verified_email()` from `MustVerifyEmail` (`docs/verification.md:138`, `:232`).
  - `#[laravel::auth::page(verification_notice)]` and `#[laravel::auth::page(verify_email)]` (`docs/verification.md:73`, `:78`).
  - `laravel::http::middleware::Throttle::per_minute(6).bucket("verification-resend")` (`docs/verification.md:62`, `:66`).
  - `laravel::auth::RequireVerifiedEmail` middleware, after `Authenticate` (`docs/verification.md:220`).
  - Errors: `laravel::url::InvalidSignature`, `laravel::auth::InvalidVerificationLink`, tested with `error.is::<T>()` (`docs/verification.md:191`, `:196`).
  - `laravel::auth::VerificationEmail` built-in mailable; `#[derive(Mailable)]` with `#[mail(subject = "...")]` for a custom one (`docs/verification.md:273`, `:284-285`); `mail::to(&user).queue(..).await?` (`:301`).
  - `update!(user { email: &form.email, email_verified_at: None })` on email change (`docs/verification.md:260`).
  - Testing: `mail::fake()`, `mail.queued::<VerificationEmail>()`, `emails[0].mailable().url`, `User::factory().unverified()` (`docs/verification.md:322-328`, `:339`).
- Canonical pattern (`docs/verification.md:170-175`):
  ```rust
  #[laravel::auth::page(verify_email)]
  pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
      verification.verify().await?;

      Ok(Redirect::intended(dashboard::show, ()).with("status", "Your email is verified."))
  }
  ```
- Feature flags / setup: three routes behind `Authenticate`: `GET /verify-email`, `POST /verify-email` (resend), `GET /verify-email/{id}/{hash}` (`docs/verification.md:57-67`); mail system and a queue (links are queued, `docs/verification.md:127`); optional template override `resources/views/vendor/laravel/auth/verify-email.html` with `url` and `minutes` variables (`:275`).
- Differs from PHP Laravel:
  - Application owns the routes and notice page; Laravel only provides extractor and middleware (`docs/verification.md:15`).
  - `send_link` queues `VerificationEmail` with a signed link valid 60 minutes, no-op if already verified (`docs/verification.md:127`).
  - `RequireVerifiedEmail` lets every logged-in user through when `User` does not derive `MustVerifyEmail` (`docs/verification.md:227`).
  - Failures are typed errors (`InvalidSignature`, `InvalidVerificationLink`, both 403) catchable in the handler (`docs/verification.md:183-184`, `:196`).
- Notes: a custom mailable is sent even to already-verified users, so check first (`docs/verification.md:307`); changing email requires clearing `email_verified_at` and re-sending, old links die because they hash the current email (`:240`, `:268`); default `User` factory creates verified users (`:339`).
- See also: authentication.md, mail.md, rate-limiting.md, urls.md, errors.md, factories.md.

## Encryption (`encryption.md`)

URL: https://laravel.com/rust/docs/encryption

- Purpose: AES encryption with MAC for stored secrets, plus `Encrypted<T>` model columns and key rotation.
- Key APIs:
  - `laravel::crypt::encrypt_string(&str)?`, `decrypt_string(encrypted)` (errors when tampered or key lost) (`docs/encryption.md:83`, `:105`).
  - `crypt::encrypt(value)?` for any `Serialize` (JSON), `crypt::decrypt(encrypted)?` with a named target type, e.g. `let token: social::Token = crypt::decrypt(encrypted)?` (`docs/encryption.md:136`, `:148`).
  - `laravel::crypt::Encrypted<T>` model field type: `Encrypted<String>`, `Encrypted<Vec<T>>`, `Encrypted<HashMap<K, V>>`, `Encrypted<serde_json::Value>`, `Encrypted<Struct>` (struct derives `db::Json`) (`docs/encryption.md:157`, `:226`, `:237-255`).
  - `Encrypted<T>`: no `Serialize` (needs `#[serde(skip)]`), `Debug` prints `Encrypted([redacted])`, derefs to `String`/`&str`, implements `AsRef<str>` (`docs/encryption.md:171`, `:175`, `:200`).
  - `uses_previous_key()`, `into_inner()` for re-encryption (`docs/encryption.md:292-293`).
  - `User::github_token.is_null()` works; value comparison methods do not compile on encrypted columns (`docs/encryption.md:268`).
  - Console command example: `#[command("users:reencrypt-tokens")]`, `Console`, `console.success(..)`, `User::query().filter(..).lazy_by_id(100)`, `laravel::stream::TryStreamExt` (`docs/encryption.md:276-300`).
- Canonical pattern (`docs/encryption.md:83-85`):
  ```rust
  let github_token = crypt::encrypt_string(&form.token)?;

  update!(user { github_token: Some(github_token) }).await?;
  ```
  Model column form (`docs/encryption.md:163-172`): `pub github_token: Option<Encrypted<String>>` with `#[serde(skip)]`, then `update!(user { github_token: &form.token })` (`:194`).
- Feature flags / setup: `APP_KEY` in `.env`; `laravel key:generate`, `laravel key:generate --force` (`docs/encryption.md:25-29`, `:52`); `APP_CIPHER` choices `AES-256-CBC` (default), `AES-128-CBC`, `AES-128-GCM`, `AES-256-GCM` (`:33`); `APP_PREVIOUS_KEYS` comma-separated (`:40-45`); migration column `table.text("github_token").nullable()` (`:159`).
- Differs from PHP Laravel:
  - Typed `Encrypted<T>` field replaces casts; plaintext assigned on create/update, decrypted on load (`docs/encryption.md:157`).
  - `Encrypted<T>` not serialisable, enforced at compile time (`docs/encryption.md:175`).
- Notes: changing `APP_CIPHER` later makes existing ciphertext unreadable even with `APP_PREVIOUS_KEYS` (`docs/encryption.md:33`); `key:generate` refuses to replace a set key without `--force` (`:49`); rotating the key logs everyone out unless old keys listed (`:38`); unreadable column value fails the query with an error naming the column (`:221`); cannot filter by encrypted value, store a separate hash column (`:268`); an unchanged assigned column is not rewritten (`:273`).
- See also: hashing.md, cookies.md, installation.md, urls.md, social-login.md, database.md, models.

## Hashing (`hashing.md`)

URL: https://laravel.com/rust/docs/hashing

- Purpose: bcrypt password hashing, `Password` and `PasswordHash` types, rehash checks.
- Key APIs:
  - `laravel::hash::make(&password).await?` returns `PasswordHash` (`docs/hashing.md:54`).
  - `hash::check(&plain, &hash).await` returns `bool`, false on mismatch or malformed hash (`docs/hashing.md:95-100`).
  - `hash::needs_rehash(&user.password)` (`docs/hashing.md:116`).
  - `laravel::hash::Password` form field type: debug `Password([redacted])`, validation error on over-72-byte input; `make` rejects with 422 (`docs/hashing.md:65-69`).
  - `laravel::hash::PasswordHash` model field: bound/read as text, debug `PasswordHash([redacted])`, no `Serialize` so needs `#[serde(skip)]` (`docs/hashing.md:74-90`).
  - `create!` and `update!` hash plain text assigned to `PasswordHash` columns (`docs/hashing.md:16`, `:62`).
- Canonical pattern (`docs/hashing.md:54-56`):
  ```rust
  let password = hash::make(&form.password).await?;

  create!(User { name: &form.name, email: &form.email, password }).await?;
  ```
- Feature flags / setup: `BCRYPT_ROUNDS=12` in `.env` (default 12, each increment doubles time) (`docs/hashing.md:21-25`); tests using `for_testing` hash with fewer rounds (`:27`).
- Differs from PHP Laravel:
  - Bcrypt only documented; `hash::make`/`check` are async functions, not a facade (`docs/hashing.md:14`, `:54`, `:100`).
  - Typed `Password`/`PasswordHash` that redact debug output and refuse serialisation (`docs/hashing.md:67`, `:90`).
- Notes: bcrypt uses first 72 bytes only (`docs/hashing.md:69`); `Auth::attempt` rehashes automatically, and a new hash logs the user out of other devices once (`:125`); `Auth::attempt` takes as long to fail whether or not the account exists (`:105`).
- See also: authentication.md, models.md#creating-models, database.md, testing.md#configuring-your-tests.

## Password Reset (`passwords.md`)

URL: https://laravel.com/rust/docs/passwords

- Purpose: reset token generation, reset emails, and password update via the `Passwords<User>` extractor.
- Key APIs:
  - `laravel::auth::Passwords<User>` extractor: `send_reset_link(&email).await?` (`docs/passwords.md:82`), `reset(&email, &token, &password).await?` returns user (`:138`, `:162`), `validate(&email, &token).await?` returns `Option` without consuming token (`:186`), `send_reset_link_with(&email, async |user, token| { .. })` (`:216`).
  - `#[laravel::auth::page(reset_password)]` on the reset form handler (`docs/passwords.md:123`).
  - `Params(token): Params<String>`, `Query(ResetLink { email }): Query<ResetLink>` with `#[laravel::query]` and `#[default]` (`docs/passwords.md:117-126`).
  - `laravel::auth::RedirectIfAuthenticated` around the four routes (`docs/passwords.md:47-54`).
  - `laravel::auth::ResetPasswordEmail` default mailable, subject "Reset your password" (`docs/passwords.md:200`); `route!(show_reset_password, token = &token, email = &form.email)?` (`:217`).
  - Testing: `mail::fake()`, `mail.queued::<ResetPasswordEmail>()`, `emails[0].mailable().token` (`docs/passwords.md:245-254`).
- Canonical pattern (`docs/passwords.md:78-88` and `:138`):
  ```rust
  pub async fn send_reset_link(
      passwords: Passwords<User>,
      Valid(form): Valid<ForgotPassword>,
  ) -> laravel::Result<Redirect> {
      passwords.send_reset_link(&form.email).await?;

      Ok(
          Redirect::back()
              .with("status", "If that email has an account, we've sent it a reset link."),
      )
  }
  ```
  ```rust
  passwords.reset(&form.email, &form.token, &form.password).await?;
  ```
- Feature flags / setup: `impl From<&User> for Address` (`docs/passwords.md:25-33`); running queue worker, since reset emails are queued (`:35`); shared default cache store for tokens, `database` or `redis`, not `memory`, with multiple servers (`:37`); production answers only `APP_URL` host and subdomains, extra domains via trusted hosts (`:39`); four routes `GET /forgot-password`, `POST /forgot-password`, `GET /reset-password/{token}`, `POST /reset-password` (`:49-54`); optional template `resources/views/vendor/laravel/auth/reset-password.html` with `url` and `minutes` (`:202`).
- Differs from PHP Laravel:
  - Application owns routes and forms; extractor `Passwords<User>` instead of a facade/broker (`docs/passwords.md:16`).
  - `reset` does not log the user in; pass the returned user to `auth.login` (`docs/passwords.md:151`).
  - Invalid token gives validation error on `email`: "This password reset token is invalid." (`docs/passwords.md:146`).
- Notes: token single-use, valid 60 minutes; a second request within 60 seconds sends nothing, otherwise replaces the previous link (`docs/passwords.md:91`, `:146`); reset logs the user out on every device (`:146`); `send_reset_link` response never reveals whether an account exists (`:91`); queue via `mail::to(..).queue(..)` (encrypted) rather than a plain queued job when sending the token (`:230`).
- See also: authentication.md, mail.md, queues.md, cache.md, middleware.md, queues.md.

## Social Login (`social-login.md`)

URL: https://laravel.com/rust/docs/social-login

- Purpose: OAuth login with Google, GitHub, Microsoft and custom providers through `laravel::auth::social`.
- Key APIs:
  - `social::redirect(provider)` returns `laravel::Result<Redirect>` (`docs/social-login.md:166`); `social::user(provider).await?` returns `social::User` (`:199`).
  - `social::provider(Provider::GITHUB).scopes(["repo"]).redirect()` and `.with([("prompt", "select_account")])` (`docs/social-login.md:292`, `:299`); `with` panics on `state`, `scope`, `redirect_uri` and a few others (`:302`).
  - `social::Provider` (consts `Provider::GOOGLE`, `GITHUB`, `MICROSOFT`; usable as a `Params<Provider>` and as a model field `Option<Provider>`) (`docs/social-login.md:127`, `:165`, `:292`).
  - `social::User` fields: `provider`, `id`, `name`, `nickname`, `email: Option<Email>` (`address`, `verified`), `avatar`, `token: Token`, `raw: serde_json::Value`; `verified_email()` (`docs/social-login.md:309-318`, `:223`).
  - `social::Token`: `access`, `refresh`, `expires_at`, `scopes` (`docs/social-login.md:320`); storable as `Option<Encrypted<Token>>` (`:333`).
  - `social::Error::{Denied (403), InvalidState (403), Provider (502)}` (`docs/social-login.md:270-280`).
  - `social::Driver` trait: `authorize_url`, `token_url`, `scopes`, `async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error>` (`docs/social-login.md:390-406`); `tokens.user_info(url)`, `tokens.access_token()`, `tokens.id_token()` (`:404`, `:485`, `:508`); `social::Profile`, `social::Email` (`:464`, `:491-498`).
  - `app.social().extend("gitlab", |config| GitLab { .. })` in `.with_services` (`docs/social-login.md:434`); `config.section::<GitLabConfig>()` with `#[derive(Debug, Clone, Section)]` and `#[env("GITLAB_URL", default = "https://gitlab.com")]` (`:417-419`, `:435`).
  - `laravel::abort_if(cond, 403)?` (`docs/social-login.md:368`).
  - Testing: `social::fake().with(Provider::GOOGLE, social::User::fake("google-123").name(..).verified_email(..))`, `.raw(json!(..))`, `.unverified_email`, `.denied(Provider::MICROSOFT)`, `social.assert_redirected(..)`, `app.assert_database_has(..)` (`docs/social-login.md:523-561`).
- Canonical pattern (`docs/social-login.md:165-167`, `:199`):
  ```rust
  pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
      social::redirect(provider)
  }
  ```
  ```rust
  let profile = social::user(provider).await?;
  ```
- Feature flags / setup:
  - `.env`: `GOOGLE_CLIENT_ID`/`_SECRET`, `GITHUB_CLIENT_ID`/`_SECRET`, `MICROSOFT_CLIENT_ID`/`_SECRET` (`docs/social-login.md:33-42`).
  - Callback URL expected `/auth/{provider}/callback`; override with `GOOGLE_REDIRECT_URI`, `GITHUB_REDIRECT_URI`, `MICROSOFT_REDIRECT_URI` (`:44-50`).
  - `GITHUB_URL` for GitHub Enterprise Server (`:62-66`); `MICROSOFT_TENANT` values `common`, `organizations`, `consumers`, tenant ID (`:73-80`); `xms_edov` optional claim on the ID token (`:82`).
  - Migration adds `provider`, `provider_id` and unique index, makes `password` nullable (`:93-103`); model `password: Option<PasswordHash>` (`:124`).
  - Routes in `web` group under `RedirectIfAuthenticated` (`:26`, `:151-154`).
  - Custom provider env vars named after the provider with `-` replaced by `_` (e.g. `GITLAB_WORK_CLIENT_ID`) (`:442`).
- Differs from PHP Laravel:
  - Built in to the framework (`laravel::auth::social`) rather than a separate package; free functions, not a facade (`docs/social-login.md:24`).
  - Typed `Provider`, `social::User`, `Token` and `social::Error` variants mapped to HTTP statuses (`docs/social-login.md:270-280`).
  - OAuth state, PKCE and token exchange handled automatically for custom providers (`docs/social-login.md:378`).
  - Unconfigured provider returns 404 and logs a warning naming missing env vars (`docs/social-login.md:170`).
- Notes: look users up by `profile.provider` and `profile.id`, never by email alone (`docs/social-login.md:252`); link by `verified_email()` only, and clear the password of an unverified existing account before linking (`:261-263`); `verified_email` trusts the provider claim (WARNING at `:455`); fake user's `raw` is `null` (`:547`); nickname `None` for Google/Microsoft, avatar `None` for Microsoft (`:314`, `:316`); empty `id` or driver error gives 502 (`:506`); registering `google`/`github`/`microsoft` replaces the built-in driver, packages use the service provider `register` method (`:452`).
- See also: authentication.md, session.md, passwords.md, verification.md, encryption.md, configuration.md, packages.md, http-client.md.

## Mail (`mail.md`)

URL: https://laravel.com/rust/docs/mail

- Purpose: mailable structs rendered through views and delivered by Resend, SES, log, failover or a custom transport.
- Key APIs:
  - `#[derive(Mailable)]` with `#[mail(subject = "...", view = "...", text = "...")]`; `{field}` placeholders in subject; view defaults to kebab-case struct name under `resources/views/mail/` (`docs/mail.md:170-206`, `:178-182`).
  - Field attributes `#[mail(to)]`, `#[mail(cc)]`, `#[mail(bcc)]`, `#[mail(reply_to)]`, `#[mail(attach)]` (`docs/mail.md:222-234`).
  - Manual `impl Mailable { fn build(&self) -> laravel::Result<Message> }` (`docs/mail.md:251-260`); `Message::new()` builder methods `from`, `reply_to`, `to`, `cc`, `bcc`, `subject`, `view`, `html`, `text`, `attach`, `embed`, `header`, `tag`, `with` (`:263-277`); `Message` implements `Mailable` (`:281-289`).
  - `mail::to(..)` then `.queue(m)`, `.send(m)`, `.send_background(m)` (sync, no `.await`) (`docs/mail.md:468`, `:482`, `:580`); `mail::queue`, `mail::send`, `mail::send_background` for `#[mail(to)]` mailables (`:487-490`); `mail::mailer("ses").to(..).send(..)` (`:65`).
  - Queue options: `.delay(10.minutes())`, `.on_connection("redis")`, `.on_queue("mail")` with `laravel::time::ToSpan` (`docs/mail.md:536-543`).
  - Recipients: `&str`, `String`, `(email, name)`, `Address`, arrays/`Vec`/slices; `laravel::mail::Address::new(..).with_name(..)` via `From<&User> for Address` (`docs/mail.md:496-516`); works with `Authenticated<User>` (`:518-528`).
  - Attachments: `laravel::mail::Attachment::{from_path, from_url, from_bytes, from_upload(&file).await?, from_storage, from_storage_disk}` plus `.name(..)`, `.content_type(..)` (`docs/mail.md:604-633`, `:638`, `:669`); inline `embed("logo", Attachment)` with `cid:logo` (`:690-691`).
  - Resend options: `laravel::mail::resend::Template::new("welcome").variable(..)`, `resend::Topic::new("product-updates")` via `.with(..)` (`docs/mail.md:84-97`).
  - Config: `Mail::from_env(env)`, `mail.add_mailer("marketing", Resend::new(..))`, `#[config::section]`, `MailerConfig::failover(["ses", "resend"])`, `MailerConfig::custom("postmark")` (`docs/mail.md:131`, `:141-151`, `:763`).
  - Transport: `laravel::mail::{Email, SentMessage, Transport}`, `async fn send(&self, email: &Email) -> laravel::Result<SentMessage>`, `SentMessage::new(id)`, `app.mail().extend("postmark", async |app, _mailer| ..)`, `email.to()`, `from()`, `subject()`, `html()`, `text()` (`docs/mail.md:720-770`); `TransportOption` with `const NAME`, `email.option::<T>()?` (`:790-806`).
  - Views: `{% extends "laravel::mail.message" %}`, `{% import "laravel::mail.components" as mail %}`, `mail.button(label, url, color="primary", align="left")`, `{% call mail.panel() %}`, `mail.table()`, `mail.subcopy()`, `mail.header(name, url, logo=none)`, `mail.footer()` (`docs/mail.md:298-317`, `:332-339`); blocks `content`, `subcopy`, `header`, `footer`, `head` (`:343-349`); variables `app_name`, `app_url`, `mail_logo`, `mail_text` (`:351`, `:373`).
  - Preview: mailables, `Message`, `Email` implement `IntoResponse`; `mail::render(mailable)?` returns `Email` (`docs/mail.md:428-447`).
  - Testing: `mail::fake()`; `assert_sent`, `assert_queued`, `assert_sent_where`, `assert_queued_where`, `assert_sent_times`, `assert_queued_times`, `assert_not_sent`, `assert_nothing_sent`, `sent`, `queued`; recorded email `subject()`, `html()`, `text()`, `has_to`, `has_cc`, `has_bcc`, `mailable()`, `connection()`, `queue()`, `delay()` (`docs/mail.md:845-876`).
- Canonical pattern (`docs/mail.md:170-175`, `:468`):
  ```rust
  #[derive(Mailable)]
  #[mail(subject = "Your order has shipped")]
  pub struct OrderShipped {
      pub order: Order,
      pub url: String,
  }
  ```
  ```rust
  mail::to(&order.user).queue(OrderShipped::new(order)?).await?;
  ```
- Feature flags / setup:
  - Env vars `MAIL_MAILER` (default `log`), `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME`, `MAIL_QUEUE_CONNECTION`, `MAIL_QUEUE`, `MAIL_LOGO_URL` (`docs/mail.md:41-46`).
  - Transports `resend`, `ses` (needs Cargo feature `ses`), `log`, `failover` (`docs/mail.md:53-58`); `laravel-rust = { version = "0.1", features = ["ses"] }` (`:108`).
  - Resend: `RESEND_API_KEY` (no Cargo feature) (`docs/mail.md:71-76`); SES: `AWS_DEFAULT_REGION`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_SESSION_TOKEN`, `SES_CONFIGURATION_SET` (`:111`).
  - Custom mailer config file `src/config/mail.rs` plus `mod mail;` in `src/config/mod.rs` (`:137-158`); custom transport registered in `src/app.rs` via `.with_config` and `.with_services`, env `POSTMARK_TOKEN` (`:744-779`).
  - Queued mail needs a queue worker (cross-reference at `docs/mail.md:533`).
- Differs from PHP Laravel:
  - Mailable is a struct whose fields feed the view directly (must be `Serialize`) (`docs/mail.md:178`).
  - Views use a Jinja-like template syntax (`{% extends %}`, `{% call %}`) with macro components, not Blade (`docs/mail.md:298-317`).
  - `Mailable::build` borrows `&self` so the fake can retain the mailable (`docs/mail.md:279`).
  - No bundled SMTP transport (`docs/mail.md:34`); default mailer is `log` (`:60`).
  - `render` and validation happen at call time on all three delivery methods; queued email is rendered and encrypted with the app key at queue time (`docs/mail.md:476`, `:546`).
  - `send_background` is an in-process task, not retried (`docs/mail.md:485`).
- Notes: sending takes ownership of the mailable (`docs/mail.md:474`); queued email content is fixed at queue time, use your own job + `send` for fresh data (`:548`); attachments total at most 25 MiB (`:612`); `from_bytes` and `from_upload` serialise bytes into the queued payload, storage attachments store only the path (`:640`); template-only Resend emails fail on SES (`:100`); `4xx` from `ensure_successful` other than 408, 409, 429 fails the email without retry (`:742`); mail views get no session, validation errors or shared view data (`:321`); logo must be PNG, at most 400 px wide and 64 px tall, no SVG (`:323`); `send_background` waits for an open transaction to commit (`:583`).
- See also: views.md, templates.md, models.md, queues.md, configuration.md, packages.md, http-client.md, requests.md, filesystem.md, scheduling.md, tracing.md, logging.md, authentication.md.

## Notifications (`notifications.md`)

URL: https://laravel.com/rust/docs/notifications

- Purpose: describe one event once and build per-channel messages (mail, SMS, Slack, package channels) for each notifiable.
- Key APIs:
  - `#[notification]` on an `impl` of a data struct; per-channel methods `mail(&self, &Notifiable) -> impl Mailable`, `sms(..) -> String | &str | sms::Message`, `slack(..) -> laravel::Result<Message>` (`docs/notifications.md:43-52`, `:84-90`, `:104`); all methods in one `impl` share one notifiable type (`:55`).
  - Notifiable traits `laravel::notification::{ReceivesMail, ReceivesSms, ReceivesSlack}`: `mail_address() -> Option<Address>`, `sms_number() -> Option<PhoneNumber>`, `slack_route() -> Option<Route>` (`docs/notifications.md:124-144`); `laravel::sms::PhoneNumber::new`, `laravel::slack::Route::channel` (`:136`, `:142`).
  - `notification::to(&x).queue(n).await?` / `.send(n).await?`; `to` accepts a single reference, slice, `Vec`, `Vec` of references, `Authenticated<User>`, or loaded relationship (`docs/notifications.md:171-179`); `notification::to(teams.as_slice())` to disambiguate (`:192`).
  - Queue options `.delay(5.minutes())`, `.on_queue("notifications")`, `on_connection` (`docs/notifications.md:203-212`).
  - Channel selection: `fn channels(&self, user: &User, channels: &mut Selected<Self, User>)` with `channels.add(Mail)`, `Sms`, `Discord`; types `laravel::notification::{Mail, Selected, Sms}` (`docs/notifications.md:223-235`).
  - Slack message building: `laravel::slack::{Button, Message, Section}`, `Section::new(..).field(..)`, `.actions([Button::link(..)])` (`docs/notifications.md:100-110`).
  - Package channels: `#[via(Discord)]` on a method; `laravel::notification::Receives` with `impl Receives<Discord> for User { fn route(&self) -> Option<String> }` (`docs/notifications.md:260`, `:270-274`).
  - Writing a channel: unit struct, `#[notification::channel(name = "discord")]` on `impl`, `async fn send(route, message) -> laravel::Result<()>`, optional `fn check(message: &M) -> laravel::Result<()>`, `laravel::abort_with(500, "...")` (`docs/notifications.md:324-342`).
  - Testing: `notification::fake()`; `assert_sent`, `assert_sent_to`, `assert_sent_to_where`, `assert_not_sent_to`, `assert_sent_where`, `assert_sent_times`, `assert_not_sent`, `assert_nothing_sent`, `sent`; `SentNotification` methods `notification()`, `queued()`, `mail()`, `mailable::<M>()`, `sms()`, `message::<C>()` (`docs/notifications.md:395-444`).
- Canonical pattern (`docs/notifications.md:43-52`, `:171-173`):
  ```rust
  #[notification]
  impl InvoicePaid {
      fn mail(&self, user: &User) -> impl Mailable {
          InvoicePaidEmail { name: user.name.clone(), invoice_id: self.invoice.id }
      }

      fn sms(&self, _user: &User) -> String {
          format!("Invoice #{} is paid. Thanks!", self.invoice.id)
      }
  }
  ```
  ```rust
  notification::to(&invoice.user)
      .queue(InvoicePaid { invoice: invoice.clone() })
      .await?;
  ```
- Feature flags / setup: configure mail, SMS and Slack first (`docs/notifications.md:22`); queue worker needed for `queue` (`:198`); env `MAIL_QUEUE_CONNECTION`, `MAIL_QUEUE`, `SMS_QUEUE_CONNECTION`, `SMS_QUEUE`, `SMS_FROM` (`:82`, `:212`); package channels need a package providing the channel type (e.g. `discord_notifications`, example only) (`:249`).
- Differs from PHP Laravel:
  - A notification is a plain struct with an `impl` annotated `#[notification]`, not a class with `via`/`toMail` (`docs/notifications.md:29`).
  - Channel methods are synchronous, called where the notification is dispatched (`docs/notifications.md:57`).
  - Missing `Receives*` impl for a built channel is a compile error; returning `None` from one skips the channel silently (`docs/notifications.md:147-149`).
  - `channels.add(Channel)` is type-checked against `#[via]` method and `Receives<C>` impl (`docs/notifications.md:298`).
  - `queue` dispatches one job per notifiable and channel (`docs/notifications.md:210`).
- Notes: `channels` can't await, fail or query the database (`docs/notifications.md:239`); errors from channel methods abort before any delivery (`:57`); queued inside a transaction waits for commit and is discarded on rollback (`:214`); channel `name` defaults to full module path if omitted, so set it explicitly for queue stability (`:349-351`); channel `send` argument types must be `Serialize + Deserialize` (`:345`); while `notification::fake()` is active, the mail and SMS fakes do not see notification messages (`:448`); Slack and package channel jobs use the default connection and queue (`:212`).
- See also: mail.md, sms.md, slack.md, models.md, queues.md, context.md, database.md, model-relationships.md, authentication.md, configuration.md.

## Slack (`slack.md`)

URL: https://laravel.com/rust/docs/slack

- Purpose: Slack Block Kit notifications with escaping, per-workspace routing, and interactive buttons/menus handled as queued actions.
- Key APIs:
  - `laravel::slack::Message::new(text)` with `.header`, `.section`, `.divider`, `.image(url, alt)`, `.actions([..])`, `.context([..])`, `.block(..)` (`docs/slack.md:274-288`, `:291-299`); options `.thread(ts)`, `.reply_broadcast()`, `.unfurl_links(false)`, `.unfurl_media(false)`, `.username`, `.icon_emoji`, `.icon_url` (`:311-322`); `message.builder_url()`, `message.text()` (`:306`, `:539`).
  - `Section::new(..)` with `.field(k, v)` (up to ten), `.accessory(..)` (`docs/slack.md:277-280`, `:301`); `Image::new(url, alt)`.
  - `Button::link(label, url)`, `Button::action(label, action)`, `.primary()`, `.danger()`, `.confirm("...")` (`docs/slack.md:303`, `:407`).
  - Escaping/markup: `slack::markdown!(..)`, `slack::mention(id)`, `slack::link(url, label)`, `slack::date(ts)`, `Markdown::raw(..)` (`docs/slack.md:241-247`).
  - Routing: `laravel::slack::Route::channel(id_or_name)`, `Route::webhook(url)`, `.token(..)` on a route; `ReceivesSlack::slack_route() -> Option<Route>` (`docs/slack.md:83-88`, `:100-104`, `:211-218`).
  - OAuth install: `slack::authorize_url(&state, ["chat:write", "incoming-webhook"])?`, `slack::install(&code).await?` giving `installation.webhook` (`channel_id`) and `installation.bot_token` (`docs/slack.md:147-150`, `:167-173`); `laravel::str::random(40)`, `session.put`, `session.pull::<String>`, `laravel::abort_unless(cond, 403)?` (`:143-165`).
  - Interactions: `slack::interactions` route handler (`docs/slack.md:348`); `#[slack::action]` on `impl` with `async fn handle(self, interaction: &Interaction) -> laravel::Result<()>`; accepts `#[job]` options e.g. `#[slack::action(name = "refund", queue = "slack", tries = 3)]` (`:374-376`, `:417`); `handle` may also take `Inject<T>` and `Section<T>` and return `()` or `laravel::Result<()>` (`:410`).
  - `Interaction`: `user_id()`, `reply(..)`, `update(..)`, `delete()`, `selected_user()`, `selected_conversation()` (`docs/slack.md:377`, `:380`, `:397`, `:473`, `:478`, `:496`, `:509`, `:515`).
  - Menus: `Select::new(..).option(label, action)` (max 100), `Overflow::new().option(..)` (max 5), `UsersSelect::new(label, action)`, `ConversationsSelect::new(label, action)` (`docs/slack.md:433-486`).
  - Testing: `notification::fake()`, `notifications.assert_sent_to_where::<Deployed>(&team, |sent| sent.message::<Slack>()..)` (`docs/slack.md:534-540`).
- Canonical pattern (`docs/slack.md:37-49`):
  ```rust
  #[notification]
  impl Deployed {
      fn slack(&self, _team: &Team) -> Message {
          Message::new(format!("{} was deployed", self.site))
              .header("Deployment finished")
              .section(Section::new(slack::markdown!(
                  "Deployed `{}` to *{}*.",
                  self.commit,
                  self.site,
              )))
              .actions([Button::link("View deployment", &self.url).primary()])
      }
  }
  ```
- Feature flags / setup:
  - `SLACK_BOT_TOKEN` (bot scope `chat:write`; `chat:write.public` for public channels without invite; `chat:write.customize` for username/icon) (`docs/slack.md:57-65`, `:313`).
  - `SLACK_SIGNING_SECRET` for interactions (`docs/slack.md:67`, `:353`); `SLACK_CLIENT_ID`, `SLACK_CLIENT_SECRET` for distributed app (`:122-125`).
  - Route `route.post("/slack/interactions", slack::interactions)` in `routes::api` (skips CSRF) (`docs/slack.md:342-350`); Socket Mode must be off (`:352`); queue worker or `QUEUE_CONNECTION=sync` in dev (`:355`).
  - Connect/callback routes under `Authenticate` in `routes::web` (`docs/slack.md:183-194`); actions discovered when their module is declared in `src/lib.rs` (`:360`).
  - Per-workspace token stored as `slack_bot_token: Option<Encrypted<String>>` (`docs/slack.md:134`, `:205`).
- Differs from PHP Laravel:
  - Laravel escapes `&`, `<`, `>` in every string given to a message; raw markup only via `Markdown::raw` (`docs/slack.md:237`).
  - Messages are checked against Block Kit limits before sending, so over-limit messages fail in tests (`docs/slack.md:328`).
  - Interaction actions are typed serializable structs run as queued jobs, discovered automatically (`docs/slack.md:360`, `:414`).
- Notes: webhooks cannot post to arbitrary channels or customise sender, and ignore username/icon (`docs/slack.md:107`, `:313`); limits cited: 50 blocks, 3,000 chars section text, 75 chars button label, 100 select options, 5 overflow options (`:328`, `:433`, `:445`); Slack permits five replies per interaction within 30 minutes (`:518`); action fields are stored in the message and anyone who sees the button can click, so check authorization in `handle` (`:412`); canceled OAuth callback responds `400` (`:181`); Slack expects response within 3 seconds (`:355`); never pass user text to `Markdown::raw` (`:262`); to inspect sent JSON, fake the HTTP client and read the `slack.com/api/chat.postMessage` request (`:546`).
- See also: notifications.md, encryption.md, queues.md, http-client.md.

## SMS (`sms.md`)

URL: https://laravel.com/rust/docs/sms

- Purpose: send text messages through Telnyx (or the `log` sender in development), directly or queued.
- Key APIs:
  - `laravel::sms::to(number)` accepting `&str`, `String`, or `PhoneNumber`; `.send(body_or_Message).await?`, `.queue(body).await?`, `.sender("alerts")` (`docs/sms.md:79`, `:98`, `:120`, `:134`).
  - `laravel::sms::Message::new(text).from("+15555550199")` (`docs/sms.md:108-112`).
  - Queue options `.delay(5.minutes())`, `.on_queue("sms")` with `laravel::time::ToSpan` (`docs/sms.md:131-137`).
  - Config: `laravel::config::sms::Telnyx::new(key).messaging_profile_id(..).from(..)`, `config.sms.add_sender("alerts", ..)` inside `.with_config(|config, env| ..)`, `env.get("TELNYX_ALERTS_KEY")` (`docs/sms.md:57-69`).
  - Testing: `sms::fake()`; `assert_sent_where`, `assert_queued_where`, `assert_sent_times`, `assert_queued_times`, `assert_nothing_sent`, `sent()`, `queued()`; message `to()`, `from()`, `text()`, queued `connection()`, `queue()`, `delay()` (`docs/sms.md:162-186`).
- Canonical pattern (`docs/sms.md:98`):
  ```rust
  sms::to(phone).send(format!("Order #{} has shipped.", order.id)).await?;
  ```
- Feature flags / setup: env `SMS_SENDER` (default `log`), `SMS_FROM`, `SMS_QUEUE_CONNECTION`, `SMS_QUEUE` (`docs/sms.md:24-28`); Telnyx: `SMS_SENDER=telnyx`, `SMS_FROM`, `TELNYX_KEY`, optional `TELNYX_MESSAGING_PROFILE_ID` (set `SMS_FROM`, the profile id, or both) (`:41-47`); `LOG_LEVEL=info,laravel::sms=debug` to see bodies locally (`:33`); queue worker for `queue` (`:127`).
- Differs from PHP Laravel:
  - Provider is Telnyx with a `log` default sender; no Vonage/other drivers documented (`docs/sms.md:15`, `:26`).
  - Recipient and body validated before calling Telnyx, so invalid input fails at the `send` call (`docs/sms.md:115`).
  - Queued job holds the message encrypted with the app key; retries reuse the same Telnyx idempotency key (`docs/sms.md:140`).
- Notes: numbers must be E.164, formatting characters are stripped, numbers without country code fail (`docs/sms.md:120-122`); messages not truncated, Telnyx bills per segment (160 chars GSM / 70 with emoji or non-GSM) (`:115`); `send` returns on Telnyx acceptance, carrier refusals (e.g. unregistered 10DLC) show only in the Telnyx portal (`:49`); a sender's `from` replaces `SMS_FROM`, a message-level `from` overrides both (`:72`); queued job waits for transaction commit, rollback discards it (`:140`).
- See also: notifications.md#sms-messages, models.md, queues.md.

## Dates and Time (`time.md`)

URL: https://laravel.com/rust/docs/time

- Purpose: Jiff re-exported as `laravel::time`, with the `Dates` helper trait, spans, parsing, storage and clock control in tests.
- Key APIs:
  - Types `ZonedDateTime`, `Timestamp`, `civil::Date`; `laravel::now()` returns `ZonedDateTime` in UTC; `laravel::time::today()` returns `civil::Date` (`docs/time.md:23-27`, `:34-44`).
  - `laravel::time::Dates` trait (in prelude): `is_past`, `is_future`, `is_today`, `is_tomorrow`, `is_yesterday`, `is_weekend`, `is_weekday`, `is_same_day`, `is_between`, `plus`, `minus`, `diff_in_days`/`hours`/`minutes`/`seconds`, `format`, `for_humans`, `compact_for_humans` (`docs/time.md:29`, `:120-140`, `:162`, `:186-198`).
  - `in_tz("America/Chicago")?` (`docs/time.md:52`, `:137`); `format("%B %-d, %Y")` strftime directives, panics on invalid format (`:60-73`).
  - `laravel::time::ToSpan`: `1.week()`, `3.days()`, `2.hours().minutes(30)`, `1.month()`, `10.minutes()` (`docs/time.md:92-101`, `:211`).
  - Jiff methods: `start_of_day()?`, `end_of_day()?`, `first_of_month()?`, `last_of_month()?`, `round(Unit::Minute)?`, `since`, `until((Unit::Day, &deadline))?`, `get_hours()`, `checked_add`, `checked_sub`, `civil::date(2026, 10, 5).at(14, 30, 0, 0).in_tz(..)?`, `civil::Date::strptime("%d/%m/%Y", &input)?` (`docs/time.md:105-115`, `:170-184`, `:103`, `:241`, `:244`).
  - Parsing `"..".parse()?` into `Timestamp`, `ZonedDateTime`, `civil::Date` (`docs/time.md:233-235`).
  - `ExactDuration` for configured durations; `config.session.lifetime = 2.hours().into()` (`docs/time.md:216-221`).
  - Template filters `date`, `date("%b %-d, %H:%M")`, `date(tz="America/Chicago")`, `for_humans` (`docs/time.md:78-84`).
  - Storage: `db::FromRow` with `Timestamp` and `civil::Date`, `db::col("created_at").gt(..)` (`docs/time.md:255-266`).
  - Testing: `app.travel(31.days())` (`docs/time.md:293`).
- Canonical pattern (`docs/time.md:93-98`):
  ```rust
  use laravel::time::{Dates, ToSpan};

  let now = laravel::now();

  now.plus(1.week());
  now.minus(3.days());
  ```
- Feature flags / setup: none; `DB_TIME_PRECISION` env customises stored precision (default microseconds, 6 digits) (`docs/time.md:268`).
- Differs from PHP Laravel:
  - Jiff types replace Carbon; `Timestamp` for storage, `ZonedDateTime` for display (`docs/time.md:19-27`, `:249`).
  - No application-wide timezone: clock, test time travel and scheduler use UTC; convert with `in_tz` for display (`docs/time.md:49`).
  - Durations are spans like `10.minutes()` accepted wherever Laravel takes a duration (cache TTL, job delay) (`docs/time.md:203`).
  - Always read the clock with `laravel::now()` so tests can move it (`docs/time.md:44`).
- Notes: `format` panics on an invalid format (`docs/time.md:73`); `plus`/`minus` can panic outside years -9999 to 9999, use `checked_add`/`checked_sub` for user input (`:103`); `Timestamp` formats and compares in UTC, so `in_tz` before `is_today` etc. (`:73`, `:134`); `is_between` is inclusive (`:140`); `Timestamp` serialises as RFC 3339 text (`:270`); `laravel::now().end_of_day()?` accepted for job delays and temporary URL expiry (`:214`).
- See also: prelude.md, templates.md, scheduling.md#timezones, cache, configuration.md, requests.md, validation.md, schema.md, database.md, inertia.md, testing.md#time-travel.

## Lottery (`lottery.md`)

URL: https://laravel.com/rust/docs/lottery

- Purpose: run code on a fraction of calls using odds, with test controls.
- Key APIs:
  - `laravel::lottery::Lottery::odds(wins, out_of).draw()` returns `bool` (`docs/lottery.md:22`).
  - Test controls `Lottery::always_win()`, `Lottery::always_lose()`, `Lottery::fix([true, false])`, `Lottery::determine_results_normally()` (`docs/lottery.md:65-74`).
- Canonical pattern (`docs/lottery.md:22`):
  ```rust
  let survey = Lottery::odds(1, 20).draw();
  ```
- Feature flags / setup: none.
- Differs from PHP Laravel:
  - Draw is a plain `Lottery::odds(wins, out_of).draw()` call returning `bool`, usable anywhere, no facade (`docs/lottery.md:15`, `:22`).
  - Test overrides apply per isolated test application, so parallel tests are unaffected (`docs/lottery.md:77`).
- Notes: every `draw` is independent, for a stable per-user result use a feature flag (`docs/lottery.md:28`); framework session-cleanup draws (2 in 100) and feature-flag draws are also affected by the test controls (`docs/lottery.md:10`, `:61`); `Lottery::fix` results apply in global draw order, including session middleware and `ShareFeatures` draws, so prefer `always_win`/`always_lose` or `feature::fake` (`:79`).
- See also: session.md#the-database-session-table, feature-flags.md.

## Strings (`strings.md`)

URL: https://laravel.com/rust/docs/strings

- Purpose: `Str` extension trait on `&str`/`String` plus random identifier functions in `laravel::str`.
- Key APIs:
  - `laravel::str::Str` trait, imported by the prelude (`docs/strings.md:17`, `:28`).
  - Case: `snake`, `kebab`, `studly`, `camel`, `title`, `headline`, `upper_first`, `lower_first`, `split_upper`, `slug`, `slug_with("_")`, `ascii` (`docs/strings.md:44-55`).
  - Plurals: `plural`, `singular` (English rules) (`docs/strings.md:64-69`).
  - Substrings: `after`, `after_last`, `before`, `before_last`, `between`, `between_first`, `chop_start`, `chop_end`, `take` (`docs/strings.md:80-88`).
  - Replacing: `start`, `finish`, `replace_last`, `replace_start`, `replace_end`, `swap(&[(..)])` (`docs/strings.md:97-102`).
  - Shortening: `limit`, `limit_with`, `words`, `words_with`, `excerpt(phrase, radius)` returning `Option`, `word_wrap`, `word_count` (`docs/strings.md:115-121`).
  - Padding/masking: `pad_start`, `pad_end`, `pad_both`, `mask('*', 3..)`, `squish`, `deduplicate`, `digits` (`docs/strings.md:130-137`).
  - Matching: `resembles` with `*` wildcard (`docs/strings.md:147-149`).
  - Random: `str::random(40)`, `str::password(16)`, `str::uuid()`, `str::uuid7()`, `str::ulid()`, types `laravel::str::{Ulid, Uuid}` (`docs/strings.md:160-166`).
- Canonical pattern (`docs/strings.md:22-25`):
  ```rust
  use laravel::prelude::*;

  let slug = "My First Post".slug();                                       // my-first-post
  let label = "first_name".headline();                                     // First Name
  ```
- Feature flags / setup: none.
- Differs from PHP Laravel:
  - Methods are extension-trait calls on `&str`, not `Str::` static helpers or a fluent `Stringable` (`docs/strings.md:17`).
  - Lengths, positions and widths count Unicode characters, not bytes (`docs/strings.md:30`).
  - Slicing methods return `&str`; transforming methods return `String` (`docs/strings.md:30`).
  - `Uuid` and `Ulid` are typed values usable in models, queries and route params; model primary keys of those types auto-generate (`docs/strings.md:171`).
  - Replace-all/contains left to the standard library (`replace`, `replacen`, `contains`, `starts_with`, `ends_with`) and the `regex` crate (`docs/strings.md:106`, `:152`).
- Notes: `slug` keeps accents unless `ascii` is called first (`docs/strings.md:57`); substring methods return the whole string if the search is absent (`:90`); `limit`/`words` add the ending only when cutting, not counted toward the limit (`:123`); `resembles` is case-sensitive and must match the whole string (`:144`); random functions use the OS CSPRNG (`:157`); `uuid7`/`ulid` sort chronologically, better for primary keys (`:169`).
- See also: prelude.md, models.md#primary-keys.

## Testing (`testing.md`)

URL: https://laravel.com/rust/docs/testing

- Purpose: in-process HTTP test client, assertions, database isolation, fakes, service swapping, time travel and console tests.
- Key APIs:
  - `#[laravel::test]` on test fns; no params = lightweight unit test, `app: Application` param boots a fresh isolated application; `#[laravel::test(app = app_in_euros)]` to use a factory (`docs/testing.md:46`, `:59`, `:79`, `:153-162`). Prelude `laravel::testing::prelude::*` (includes `json!`) (`:54`).
  - Requests: `app.get/post/put/patch/delete(path).await` returning `TestResponse` (`docs/testing.md:173`); builders `header`, `token`, `with_ip([203, 0, 113, 7])`, `form([..])`, `json(json!(..))`, `body(..)`, `attach(name, Attachment)`, `with_cookies_from(&resp)`, `with_session(json!(..))`, `cookie(name, value)`, `acting_as(&user)`, `follow_redirects()`, `from(path)` (`:192-208`, `:221-243`, `:257`, `:290`, `:299`, `:321`, `:349`, `:378`, `:397`).
  - Test uploads: `laravel::http::client::Attachment::{from_path, from_data(bytes, name), fake(name, kilobytes), fake_image(name, w, h)}` (`docs/testing.md:254-274`).
  - Status assertions: `assert_status`, `assert_ok`, `assert_created`, `assert_accepted`, `assert_no_content`, `assert_successful`, `assert_client_error`, `assert_server_error`, `assert_bad_request`, `assert_unauthorized`, `assert_forbidden`, `assert_not_found`, `assert_unprocessable`, `assert_too_many_requests`, `assert_internal_server_error` (`docs/testing.md:426-432`).
  - Redirects: `assert_redirect`, `assert_found`, `assert_moved_permanently`, `assert_redirect_to`, `assert_redirect_contains`, `assert_redirect_to_route`, `assert_redirect_to_signed_route`, `assert_redirect_back`, `assert_redirect_back_with_errors(&[..])`, `assert_redirect_back_without_errors` (`docs/testing.md:456-462`).
  - Headers/content: `assert_header`, `assert_header_contains`, `assert_header_present`, `assert_header_missing`, `assert_download`, `assert_see`, `assert_dont_see`, `assert_see_in_order`, `assert_see_html`, `assert_dont_see_html` (`docs/testing.md:483-487`, `:504-508`).
  - Validation: `assert_invalid`, `assert_valid`, `assert_invalid_messages`, `assert_invalid_in(form, ..)` (`docs/testing.md:529-533`).
  - Session/cookies/auth: `assert_session_has`, `assert_session_missing`, `assert_session_present`, `assert_session_where`, `assert_session_has_input`, `assert_session_missing_input`, `assert_cookie`, `assert_cookie_expired`, `assert_cookie_present`, `assert_cookie_missing`, `assert_authenticated`, `assert_authenticated_as`, `assert_guest` (`docs/testing.md:295-368`, `:401-402`).
  - Direct inspection: `status()`, `header(name)`, `cookie(name)`, `text()`, `json()` (`docs/testing.md:538`).
  - JSON: `assert_json`, `assert_json_path`, `assert_json_count`, `assert_json_count_at`, `assert_json_path_where`, `assert_json_missing_path`, `assert_exact_json`, `assert_similar_json`, `assert_json_fragment`, `assert_json_missing`, `assert_json_structure`, `assert_exact_json_structure` (`docs/testing.md:553-628`); fluent `assert_json_matches(|json| ..)` with `has`, `has_any`, `missing`, `equals`, `satisfies`, `contains`, `has_count`, `has_count_in`, `scope`, `first`, `each`, `etc()` (`:633-668`).
  - Inertia: `assert_inertia().component(..).has(..).equals(..).missing(..)` (`docs/testing.md:676-682`); views: `assert_view_is`, `assert_view_has` (`:702-703`); head: `assert_head().title(..).meta(..).missing(..)` (`:717-720`).
  - Errors: `assert_error::<E>()`, `assert_error_where(|e: &E| ..)`, `assert_reported::<E>()`, `assert_not_reported::<E>()`, `assert_nothing_reported()` (`docs/testing.md:731-738`).
  - Database: `.refresh_database()`, `.with_env`, `.with_envs`, `.for_testing(env!("CARGO_MANIFEST_DIR"))`, `.seed(..)`, `.seed_once(..)` on `ApplicationBuilder` (`docs/testing.md:125-141`, `:757`, `:817`, `:829`); `app.seed(seeders::posts).await` (`:802`); `assert_database_has`, `assert_database_missing`, `assert_database_count`, `assert_database_empty`, `assert_model_exists`, `assert_model_missing`, `.connection("reporting")` (`:858-869`); factories `User::factory().create()`, `Post::factory().for_(Post::user, &user).count(3).create()` (`:785-791`).
  - Fakes: `broadcast::fake`, `event::fake`, `feature::fake`, `storage::fake`, `client::fake`, `mail::fake`, `notification::fake`, `process::fake`, `queue::fake`, `sms::fake`; guard handle must be bound, not `let _ =` (`docs/testing.md:883-896`).
  - Services: `app.swap(Stripe::fake())` returns `Arc<T>`, `app.swap_as(Arc<dyn Trait>)`, `Inject<T>`, `app.resolve::<T>().await` (`docs/testing.md:907`, `:965`, `:1002`, `:1049`).
  - Time: `app.travel(25.hours())`, `travel_to(time)`, `freeze_time()`, `freeze_second()`, `travel_back()` (`docs/testing.md:1024`, `:1030-1035`).
  - Console: `app.command("newsletter:send --queue=high").await` with `assert_successful`, `assert_error_output_contains`, `assert_output_contains`, `assert_output_missing`, `assert_error_output_missing`, `assert_no_output`, `expects_question`, `expects_confirmation` (`docs/testing.md:1065-1074`).
- Canonical pattern (`docs/testing.md:46-49`):
  ```rust
  use laravel::testing::prelude::*;

  #[laravel::test]
  async fn the_application_returns_a_successful_response(app: Application) {
      app.get("/").await.assert_ok();
  }
  ```
- Feature flags / setup:
  - `cargo test`, `cargo test invitations`, `cargo nextest run` (`docs/testing.md:103-108`); output with `-- --nocapture` (`:548`).
  - `src/testing.rs` defines `create()` and `configure()` with `for_testing` and `with_envs([...])`: `APP_ENV=testing`, `APP_DEBUG=true`, `BCRYPT_ROUNDS=4`, `BROADCAST_CONNECTION=discard`, `CACHE_STORE=memory`, `FEATURE_STORE=memory`, `INERTIA_SSR=false`, `MAIL_MAILER=log`, `OTEL_SDK_DISABLED=true`, `QUEUE_CONNECTION=sync`, `SESSION_DRIVER=memory`, `SMS_SENDER=log`, `WORKFLOW_STORE=memory` (`docs/testing.md:113-143`).
  - `.env.testing` read instead of `.env` when present (`docs/testing.md:151`); `DATABASE_URL` from `.env`/`.env.testing` or `with_env` (`:748-757`); missing/empty `APP_KEY` auto-filled (`:145`).
  - `touch src/app.rs && cargo test` to force rebuild of DB copies (`docs/testing.md:766`).
- Differs from PHP Laravel:
  - Requests go through full middleware/routing/handler stack in process, no network port; `#[laravel::test]` params declare what the test needs (`docs/testing.md:41`, `:59`).
  - Each test has isolated services, clock, memoized values and (with `refresh_database`) a numbered database copy such as `laravel_test_1`, rolled back via an uncommitted transaction (`docs/testing.md:95`, `:108`, `:743`, `:761`, `:769`).
  - Test client marks requests same-origin so CSRF passes; cookies are not shared between requests unless `with_cookies_from` is used (`docs/testing.md:184`, `:284`).
  - Fakes return guard handles that are active until dropped (`docs/testing.md:883`).
  - Service replacement uses `app.swap` with hand-written fakes on the container, not a mocking framework (`docs/testing.md:901-973`).
  - In `testing`, all jobs go to the default queue connection (`docs/testing.md:149`).
- Notes: `Attachment::fake` is zero bytes so `image`/`mimes` rules reject it (`docs/testing.md:279`); session helpers only work on routes running session middleware (`:316`); auto-increment IDs not reset between tests, create tables in migrations not tests (MySQL `CREATE TABLE` commits), rows invisible to other processes such as a self-started queue worker (`:769-773`); `seed` and `seed_once` require `refresh_database` (`:838`); DB copies created on PostgreSQL and MySQL, user needs permission to create databases (`:761`); swap services before requests that resolve them (`:973`); `follow_redirects` stops at redirects to other sites (`:384`); `assert_json` ignores extra keys and extra trailing array items (`:553`); `assert_database_has` expects DB-native date text formats (`:867`); password fields never flashed to old input (`:406`); `console.success` writes to stderr, so use `assert_error_output_contains` (`:1072`).
- See also: prelude.md, csrf.md, middleware.md#trusting-proxies, rate-limiting.md#testing, inertia.md#testing-pages, http-client.md#attaching-files, cookies.md, views.md, head.md#testing-the-head, errors.md, migrations.md, seeding.md, factories.md, models.md#creating-models, container.md, time.md, console.md#testing-commands, plus the per-subsystem testing sections listed under Fakes (broadcasting, events, feature-flags, filesystem, http-client, mail, notifications, processes, queues, sms).
