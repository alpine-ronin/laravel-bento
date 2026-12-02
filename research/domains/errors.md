# Errors, logging and tracing (laravel-rust 0.1.4)

Docs pages: errors.md, logging.md, tracing.md. Crates: laravel-rust-core-0.1.4 (`error.rs`, `errors/`, `config/logging.rs`, `config/opentelemetry.rs`), laravel-rust-http-0.1.4 (`errors/`), laravel-rust-macros-0.1.4 (`Status`), laravel-rust-0.1.4 (`foundation/logging.rs`, builder methods).

Public paths: `laravel::{Error, Result, ErrorContext, OrAbort, abort, abort_if, abort_unless, abort_with, report}` are re-exported at the crate root (laravel-rust-0.1.4/src/lib.rs:148). `laravel::errors::{Errors, Status}` (laravel-rust-0.1.4/src/errors.rs:1). `ErrorContext` and `OrAbort` are also in the prelude; `Result` and `Error` deliberately are not (laravel-rust-0.1.4/src/prelude.rs:47, docs/prelude.md:64). `abort!` is `#[macro_export]`: `laravel::abort!`. `laravel::fail` and `laravel::errors::{panic, report}` are not re-exported or are `#[doc(hidden)]` (see Docs vs source).

## Error and Result types
- `laravel::Result` — `pub type Result<T, E = Error> = std::result::Result<T, E>;` the handler return type. laravel-rust-core-0.1.4/src/error.rs:17 docs/errors.md:53
- `laravel::Error` — `pub struct Error(Arc<Inner>)`, `#[must_use]`, `Clone`; has `Display`/`Debug` but does NOT implement `std::error::Error`, so it cannot be the `E` of `Errors::status::<E>` or `downcast_ref::<E>`. laravel-rust-core-0.1.4/src/error.rs:59
- `Error::new` — `pub fn new<E>(status: impl IntoStatusCode, error: E) -> Self where E: Into<anyhow::Error>`; `#[track_caller]`; panics if the number is not a status code. laravel-rust-core-0.1.4/src/error.rs:84 docs/errors.md:156
- `Error::msg` — `pub fn msg(message: impl Into<String>) -> Self`; a `500` failure whose message is hidden outside debug mode. laravel-rust-core-0.1.4/src/error.rs:114 docs/errors.md:71
- `Error::with_header` — `pub fn with_header<K, V>(mut self, name: K, value: V) -> Self where K: TryInto<HeaderName>, K::Error: fmt::Debug, V: TryInto<HeaderValue>, V::Error: fmt::Debug`; an invalid name or value is dropped with a logged warning, the status is kept; never overrides a header the response already has. laravel-rust-core-0.1.4/src/error.rs:152 docs/errors.md:247
- Inspection: `pub fn status(&self) -> StatusCode`, `pub fn type_name(&self) -> &'static str`, `pub fn is<E>(&self) -> bool where E: StdError + Send + Sync + 'static`, `pub fn downcast_ref<E>(&self) -> Option<&E>` (same bound), `pub fn chain(&self) -> impl Iterator<Item = &(dyn StdError + 'static)>` (context messages first, then error and causes), `pub fn location(&self) -> Option<&'static Location<'static>>`, `pub fn backtrace(&self) -> Option<&Backtrace>` (only with `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE`; not in the docs table). laravel-rust-core-0.1.4/src/error.rs:201 laravel-rust-core-0.1.4/src/error.rs:218 laravel-rust-core-0.1.4/src/error.rs:227 laravel-rust-core-0.1.4/src/error.rs:238 laravel-rust-core-0.1.4/src/error.rs:254 laravel-rust-core-0.1.4/src/error.rs:300 laravel-rust-core-0.1.4/src/error.rs:318 docs/errors.md:480
- `Error::context` — `pub fn context(mut self, context: impl fmt::Display) -> Self`; shown on the debug page and in logs, never in responses. laravel-rust-core-0.1.4/src/error.rs:284 docs/errors.md:184
- `laravel::Error` as `IntoResponse` — `impl IntoResponse for Error`: builds an empty body with `self.status()` and stores a `PendingError` extension; the `ResponseBoundary` around the route reports and renders it. laravel-rust-core-0.1.4/src/errors/report.rs:169 laravel-rust-http-0.1.4/src/errors/boundary.rs:83
- `laravel::http::IntoStatusCode` — `pub trait IntoStatusCode { fn into_status_code(self) -> StatusCode; }`, implemented only for `StatusCode` and `u16`; panics outside 100..=999. Any other integer type does not compile. laravel-rust-core-0.1.4/src/http/status.rs:5 laravel-rust-core-0.1.4/src/http/status.rs:15 laravel-rust-core-0.1.4/src/http/status.rs:21

## `?` conversions and context
- `impl<E> From<E> for Error where E: Into<anyhow::Error>` — converts any `std::error::Error + Send + Sync + 'static` (that is anyhow's own bound) and `anyhow::Error`; status `500` unless mapped or derived. laravel-rust-core-0.1.4/src/error.rs:452 anyhow-1.0.105/src/error.rs:674 docs/errors.md:53
- Do not convert: `Option` (use `or_abort`), `Result<_, String>` / `&str` errors (use `Error::msg`), errors that are not `Send + Sync` (such as `Rc` payloads), `Box<dyn Error>` without `+ Send + Sync`. A converted `Error` keeps its own status (no re-wrapping).
- `impl From<Error> for Box<dyn StdError + Send + Sync>` — for libraries taking any error (Inertia props); unboxing restores status, headers, location. laravel-rust-core-0.1.4/src/error.rs:465
- `laravel::ErrorContext<T>` — `fn context(self, context: impl fmt::Display) -> Result<T>` and `fn with_context<C>(self, context: impl FnOnce() -> C) -> Result<T> where C: fmt::Display`; blanket impl for `std::result::Result<T, E> where E: Into<Error>`, so only on `Result` (no `Option::context`). Keeps the original type, so `is::<T>()` and derived statuses still match. laravel-rust-core-0.1.4/src/error.rs:822 laravel-rust-core-0.1.4/src/error.rs:840 docs/errors.md:168
- `laravel::OrAbort<T>` — `fn or_abort(self, status: impl IntoStatusCode) -> Result<T>`, implemented for `Option<T>` only; panics on a bad status even when the value is `Some`. laravel-rust-core-0.1.4/src/error.rs:875 laravel-rust-core-0.1.4/src/error.rs:888 docs/errors.md:195

## Abort helpers
- `laravel::abort!` — `macro_rules! abort`, arms `($status:expr)`, `($status:expr, $message:literal)`, `($status:expr, $format:literal, $($argument:tt)+)`, `($status:expr, $message:expr)`; expands to `return Err(From::from(..))`, so it only works in a function returning `Result<_, E>` where `Error: Into<E>`. laravel-rust-core-0.1.4/src/error.rs:655 docs/errors.md:189
- `laravel::abort` — `pub fn abort(status: impl IntoStatusCode) -> Error`; message is the status reason; returns a value, a bare `laravel::abort(403);` statement does nothing (`#[must_use]` warning). laravel-rust-core-0.1.4/src/error.rs:694 docs/errors.md:247
- `laravel::abort_with` — `pub fn abort_with(status: impl IntoStatusCode, message: impl Into<String>) -> Error`; the message is shown to the client, also for `5xx` outside debug mode. laravel-rust-core-0.1.4/src/error.rs:716 docs/errors.md:39
- `laravel::abort_if` / `laravel::abort_unless` — `pub fn abort_if(condition: bool, status: impl IntoStatusCode) -> Result<()>`, `pub fn abort_unless(condition: bool, status: impl IntoStatusCode) -> Result<()>`; use with `?`. laravel-rust-core-0.1.4/src/error.rs:738 laravel-rust-core-0.1.4/src/error.rs:765 docs/errors.md:222
- `laravel::report` — `pub fn report(error: impl Into<Error>)`; logs and runs reporters, skips non-`5xx` and `dont_report` types; outside an application context it only logs. laravel-rust-core-0.1.4/src/error.rs:926 docs/errors.md:290
- `laravel::validation::invalid!` returns `InvalidInput`, `#[status(422)]`; browser forms redirect back with errors, API gets `422` JSON. laravel-rust-http-0.1.4/src/validation/invalid_input.rs:48 docs/errors.md:258

## `#[derive(Status)]`
- `#[proc_macro_derive(Status, attributes(status))]` — `#[status(409)]` (integer literal checked at expansion) or `#[status(StatusCode::X)]` (any expression); on a struct it is required, on an enum put it on the enum (default) and/or per variant; exactly one `#[status]` per item; no generic parameters or where clause; not on unions. laravel-rust-macros-0.1.4/src/lib.rs:46 laravel-rust-macros-0.1.4/src/status.rs:5 laravel-rust-macros-0.1.4/src/status.rs:86 docs/errors.md:120
- Generates a private `status(&T) -> Option<StatusCode>` and submits `laravel::errors::__Status` to the `inventory` registry; lookup is `downcast_ref::<T>()` on the error's top-level wrapped value. The type must already be an `Error` type (the docs derive it next to `thiserror::Error`, docs/errors.md:89). laravel-rust-macros-0.1.4/src/status.rs:67 laravel-rust-core-0.1.4/src/errors/report.rs:23 docs/errors.md:89 docs/errors.md:113
- Status precedence: status given at creation (`Error::new`) > `Errors::status` mappings (latest registered first) > derived `#[status]` > `500`. laravel-rust-core-0.1.4/src/errors/report.rs:113 laravel-rust-core-0.1.4/src/error.rs:694 docs/errors.md:148
- Cannot derive on a foreign type: map it with `errors.status::<laravel::db::sqlx::Error>(503)` in `with_errors`. docs/errors.md:148

## Mapping to responses
- Failure = `5xx` (reported, message hidden unless debug or `abort_with`); expected outcome = any other status (not reported, message of the status-setting error shown). laravel-rust-core-0.1.4/src/errors/report.rs:128 laravel-rust-core-0.1.4/src/error.rs:716 docs/errors.md:282
- JSON vs HTML: `Request::expects_json` is true for `api` group routes, `Accept` JSON, or `XMLHttpRequest` preferring `*/*` and not Inertia; the framework uses this, not `wants_json`. JSON body `{ "message": .. }`; with `APP_DEBUG` and a failure it adds `error`, `file`, `line`, `causes`. laravel-rust-http-0.1.4/src/routing/request.rs:13 laravel-rust-http-0.1.4/src/errors/mod.rs:417 docs/errors.md:330
- HTML: debug + failure renders the debug page (error, causes, route, request); otherwise the page shows the status reason, except `403` which shows the message. laravel-rust-http-0.1.4/src/errors/mod.rs:417 docs/errors.md:340
- Error views: view names `errors.<status>` then the class fallback, source cites the `4xx`/`5xx` split; data `status`, `message`; a failing view logs and falls back to the built-in page. laravel-rust-http-0.1.4/src/errors/mod.rs:494 docs/errors.md:342
- Inertia: `fn error_page(&self) -> Option<&str>` on `inertia::Middleware` renders an error as a page component. docs/errors.md:356
- Headers set with `Error::with_header` are added to every rendering, then `respond` functions run. laravel-rust-http-0.1.4/src/errors/mod.rs:352 docs/errors.md:247

## Application builder hooks
- `Application::configure().with_errors(..)` — `pub fn with_errors(self, configure: impl FnOnce(&mut Errors, &Config) + 'static) -> Self`; runs after every service provider, so its statuses and renderers replace a package's; packages use `app.errors()` in `register`. laravel-rust-0.1.4/src/foundation/mod.rs:660 docs/errors.md:473
- `laravel::errors::Errors` — `pub struct Errors` (statuses, renderers, reporters, ignored, responders, `dont_flash`). laravel-rust-http-0.1.4/src/errors/mod.rs:111
- `Errors::status` — `pub fn status<E: StdError + Send + Sync + 'static>(&mut self, status: impl IntoStatusCode) -> &mut Self`; a client status makes the type an expected outcome (never reported, never the debug page). laravel-rust-http-0.1.4/src/errors/mod.rs:171 docs/errors.md:153
- `Errors::render` — `pub fn render<E, R>(&mut self, render: impl Fn(&E, &Request, StatusCode) -> Option<R> + Send + Sync + 'static) -> &mut Self where E: StdError + Send + Sync + 'static, R: crate::http::IntoResponse`; `None` falls through to earlier renderers then the default; later registrations are tried first; the response is sent as is, so set the status (else `200`) and handle JSON yourself. laravel-rust-http-0.1.4/src/errors/mod.rs:215 docs/errors.md:416
- `Errors::report` — `pub fn report<E: StdError + Send + Sync + 'static>(&mut self, report: impl Fn(&E) + Send + Sync + 'static) -> &mut Self`; failures only; a panicking reporter is logged, the response still goes out. laravel-rust-http-0.1.4/src/errors/mod.rs:236 docs/errors.md:387
- `Errors::report_all` — `pub fn report_all(&mut self, report: impl Fn(&Error) + Send + Sync + 'static) -> &mut Self`. laravel-rust-http-0.1.4/src/errors/mod.rs:254 docs/errors.md:395
- `Errors::dont_report` — `pub fn dont_report<E: StdError + Send + Sync + 'static>(&mut self) -> &mut Self`; skips both log and reporters, still renders. laravel-rust-http-0.1.4/src/errors/mod.rs:261 docs/errors.md:403
- `Errors::dont_flash` — `pub fn dont_flash<I, S>(&mut self, fields: I) -> &mut Self where I: IntoIterator<Item = S>, S: Into<String>`; dot paths; `password`, `password_confirmation`, `current_password` are never flashed. laravel-rust-http-0.1.4/src/errors/mod.rs:277 docs/errors.md:462
- `Errors::respond` — `pub fn respond(&mut self, respond: impl Fn(crate::http::Response, &Error, &Request) -> crate::http::Response + Send + Sync + 'static) -> &mut Self`; runs on every rendered error, in registration order, each receiving the previous response. laravel-rust-http-0.1.4/src/errors/mod.rs:299 docs/errors.md:449

## Panics
- A panic in a handler or middleware is caught by the response boundary (`panic::catch_unwind`), reported as a `500` `Panic` error with file and line, and the process keeps serving. laravel-rust-http-0.1.4/src/errors/boundary.rs:83 laravel-rust-core-0.1.4/src/errors/panic.rs:130 docs/errors.md:323
- Panic rendering bypasses renderers and error views: debug mode always returns JSON `{ "message": <panic message> }`, even for browsers; non-debug returns JSON `"Server Error"` for JSON clients, else the simple built-in page. A panic inside a renderer or the error handler itself ends up in the same path. laravel-rust-http-0.1.4/src/errors/mod.rs:399 laravel-rust-http-0.1.4/src/errors/boundary.rs:101
- Panic hook: `capture_locations` installs a process-wide hook at application build time to record location and trace. laravel-rust-core-0.1.4/src/errors/panic.rs:29 laravel-rust-0.1.4/src/foundation/mod.rs:985
- Panics in tasks, ticks, boot hooks, console commands and streamed bodies are caught the same way (`panic::catch`). laravel-rust-core-0.1.4/src/errors/panic.rs:104

## Logging
- `laravel::config::logging::Logging` — `pub struct Logging { level: LogLevel, format: LogFormat, channels: Vec<LogChannel>, path: PathBuf, days: usize }`, a `#[config::section]` with `from_env`; env `RUST_LOG` then `LOG_LEVEL` (default `info`), `LOG_FORMAT` (`text`/`json`), `LOG_CHANNEL`, `LOG_DAILY_DAYS` (default 14, `0` keeps all), path default `storage/logs`. laravel-rust-core-0.1.4/src/config/logging.rs:82 docs/logging.md:39
- `LogLevel` — `pub struct LogLevel(String)` with `as_str`, `filter(&self) -> EnvFilter`; accepts filters like `info,my_app=debug`, syslog names (`notice`, `warning`, `critical`, `alert`, `emergency`); a typo is a startup error. laravel-rust-core-0.1.4/src/config/logging.rs:142 docs/logging.md:55
- `LogFormat` — `pub enum LogFormat { Text, Json }`; JSON level names are `trace, debug, info, warning, error`. laravel-rust-core-0.1.4/src/config/logging.rs:221 docs/logging.md:69
- `LogChannel` — `pub struct LogChannel { destination, level: Option<LogLevel>, format: Option<LogFormat> }`; constructors `pub const fn stderr() -> Self`, `stdout()`, `daily()`, `laravel_cloud_socket()`; `pub fn level(mut self, level: &str) -> Self` (panics at startup on a bad level), `pub const fn format(mut self, format: LogFormat) -> Self`. laravel-rust-core-0.1.4/src/config/logging.rs:245 laravel-rust-core-0.1.4/src/config/logging.rs:284 laravel-rust-core-0.1.4/src/config/logging.rs:332 laravel-rust-core-0.1.4/src/config/logging.rs:342 docs/logging.md:119
- Channels: `stderr` (default), `stdout`, `daily` (one file per day under `Logging::path`), `laravel-cloud-socket` (always JSON); every channel gets every line; listing a destination twice fails startup with `DuplicateLogChannel`. laravel-rust-core-0.1.4/src/config/logging.rs:256 laravel-rust-0.1.4/src/foundation/mod.rs:1023 docs/logging.md:92
- Writing: `tracing::{trace!, debug!, info!, warn!, error!}`, not a facade; field types need `%`/`?` unless they are tracing primitives. docs/logging.md:143 docs/logging.md:182
- `laravel::http::RequestId` — `pub struct RequestId(Arc<str>)`, a handler argument; returned in `X-Request-Id`; an incoming id of 1-128 chars `[A-Za-z0-9-_.:]` is kept, else 32 hex digits generated. laravel-rust-http-0.1.4/src/http/request_id.rs:25 laravel-rust-0.1.4/src/http.rs:32 docs/logging.md:205
- Failures log on target `laravel::errors` at `error` with fields `type`, `location`, `causes`; only `5xx` are logged. laravel-rust-core-0.1.4/src/errors/report.rs:33 docs/logging.md:237
- `Application::configure().with_logging(..)` — `pub fn with_logging(self, configure: impl FnOnce(&mut LogLayers, &Config) + 'static) -> Self`. laravel-rust-0.1.4/src/foundation/mod.rs:645 docs/logging.md:298
- `laravel::foundation::LogLayers::layer` — `pub fn layer<L>(&mut self, layer: L) -> &mut Self where L: Layer<Registry> + Send + Sync + 'static`; filter the layer itself (`with_filter(LevelFilter::ERROR)`). laravel-rust-0.1.4/src/foundation/logging.rs:57 docs/logging.md:296
- `Application::init_logging` — `pub fn init_logging(&self) -> Result<LogGuard, LoggingError>`; `run` calls it; keep the `#[must_use]` `LogGuard` alive (drop flushes and exports spans); `LoggingError` is `#[non_exhaustive]` (`Files`, `AlreadyInstalled`, `OpenTelemetry`). laravel-rust-0.1.4/src/foundation/logging.rs:162 laravel-rust-0.1.4/src/foundation/logging.rs:107 laravel-rust-0.1.4/src/foundation/logging.rs:127

## Tracing
- Cargo feature `opentelemetry` (not default) enables OTLP export and `LogLayers::tracer_provider`; without it `OTEL_*` variables do nothing. laravel-rust-0.1.4/Cargo.toml.orig:106 laravel-rust-0.1.4/src/foundation/logging.rs:86 docs/tracing.md:24
- `laravel::config::opentelemetry::OpenTelemetry` — `pub struct OpenTelemetry { endpoint, headers, service_name, resource_attributes, sampler }`; exports once an endpoint is set; `OTEL_SDK_DISABLED=true` or `OTEL_TRACES_EXPORTER=none` clears it. laravel-rust-core-0.1.4/src/config/opentelemetry.rs:121 docs/tracing.md:44
- `Sampler` — `AlwaysOn, AlwaysOff, TraceIdRatio(f64), ParentBasedAlwaysOn (default), ParentBasedAlwaysOff, ParentBasedTraceIdRatio(f64)`; ratio from `OTEL_TRACES_SAMPLER_ARG`. laravel-rust-core-0.1.4/src/config/opentelemetry.rs:167 docs/tracing.md:72
- `LogLayers::tracer_provider` — `pub fn tracer_provider(&mut self, provider: opentelemetry_sdk::trace::SdkTracerProvider) -> &mut Self`, `#[cfg(feature = "opentelemetry")]`; replaces the `OTEL_*` exporter; the logger starts before Tokio, so exporters needing a runtime (gRPC/tonic) panic. laravel-rust-0.1.4/src/foundation/logging.rs:86 docs/tracing.md:177
- Own spans: `#[tracing::instrument(skip_all, fields(user.id = user.id))]`, `.instrument(tracing::info_span!(..))`; `laravel::task::spawn` keeps the span, `tokio::spawn` does not. docs/tracing.md:129 docs/tracing.md:156

## Canonical example: errors (`errors.md`)
Handler returning `laravel::Result`:

```rust
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<User>> {
    let user = User::find_or_fail(id).await?;

    Ok(Json(user))
}
```

## Canonical example: logging (`logging.md`)
```rust
tracing::info!(post.id = post.id, user.id = user.id, "Post published");
```

## Canonical example: tracing (`tracing.md`)
```rust
#[tracing::instrument(skip_all, fields(user.id = user.id))]
pub async fn popular_posts(user: &User) -> laravel::Result<Vec<Post>> {
```

## Traps
- `laravel::abort(403);` as a statement does nothing; use `laravel::abort!(403)` or `return Err(laravel::abort(403))`. laravel-rust-core-0.1.4/src/error.rs:694
- `abort!` expands to `return`, so it cannot be used in a closure returning a non-`Result`, and the function's error type must accept `Error`. laravel-rust-core-0.1.4/src/error.rs:655
- Status arguments are `u16` or `StatusCode` only; other integer types fail to compile, and `abort(42)` compiles but panics at runtime (also `abort_if` with a false condition). laravel-rust-core-0.1.4/src/http/status.rs:5 laravel-rust-core-0.1.4/src/error.rs:738
- `Error::msg` / `.context(..)` text is hidden outside debug mode; to tell users something use `abort_with(status, msg)`. A `403` page shows the message, other HTML pages only the reason. laravel-rust-core-0.1.4/src/error.rs:114 docs/errors.md:39
- A renderer that returns `Some(response)` without a status sends `200`; renderers must also handle JSON (`request.expects_json()`). laravel-rust-http-0.1.4/src/errors/mod.rs:215 docs/errors.md:420
- Code-built `LogChannel`s replace `LOG_CHANNEL` and the per-channel `LOG_*_LEVEL` variables; call `.level(..)`. laravel-rust-core-0.1.4/src/config/logging.rs:332 docs/logging.md:136
- Panic responses skip error views, `respond` hooks, and in debug mode return JSON to browsers. laravel-rust-http-0.1.4/src/errors/mod.rs:399
- `OrAbort` and `ErrorContext` come from the prelude; without it import `laravel::{OrAbort, ErrorContext}`. `laravel::Result` and `laravel::Error` are not in the prelude: write them with the `laravel::` prefix. laravel-rust-0.1.4/src/prelude.rs:47
- Reporters and `Errors::dont_report` only matter for `5xx`; mapping a type to a `4xx` silences it everywhere, including logs. laravel-rust-core-0.1.4/src/errors/report.rs:128 laravel-rust-http-0.1.4/src/errors/mod.rs:261
- `tokio::spawn` loses request context and span; use `laravel::task::spawn`. docs/tracing.md:156

## Docs vs source
- Undocumented: fourth log channel `laravel-cloud-socket` / `LogChannel::laravel_cloud_socket` (only mentioned in passing in the JSON-format section); `Error::backtrace`; `laravel::fail(message)` (alias of `Error::msg`); `OTEL_TRACES_EXPORTER=none` (laravel-rust-core-0.1.4/src/config/opentelemetry.rs:127). laravel-rust-core-0.1.4/src/config/logging.rs:302 laravel-rust-core-0.1.4/src/error.rs:771 docs/logging.md:89
- docs/errors.md says a panic "renders a `500` response"; source returns JSON (not the debug page, not an error view) in debug mode even for browser requests. laravel-rust-http-0.1.4/src/errors/mod.rs:399 docs/errors.md:325
- Hidden/internal: `laravel::errors::__Status`, `laravel::errors::ResponseBoundary`, `Reporter`, `RecordReports`, `panic`/`report` modules are `#[doc(hidden)]` re-exports; `Error::at` is hidden. laravel-rust-http-0.1.4/src/errors/mod.rs:7 laravel-rust-core-0.1.4/src/error.rs:304
- No unstable/experimental markers found; the docs state the framework is beta (docs/installation.md:17).
