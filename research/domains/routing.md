# Routing, handlers and middleware (laravel-rust 0.1.4)

Docs pages: routing.md, handlers.md, middleware.md, urls.md, csrf.md, rate-limiting.md. Crates: laravel-rust-http-0.1.4
(router, handlers, middleware, URL generation, CSRF), laravel-rust-http-macros-0.1.4 (`#[middleware]`, `resource!`,
`#[debug_handler]`), laravel-rust-0.1.4 (re-exports, `Application` builder).

## Registration and route groups (web / api / health)
- `laravel::foundation::ApplicationBuilder::with_routing` — `pub fn with_routing(self, configure: impl FnOnce(&mut Routing, &Config) + 'static) -> Self` — runs after all providers added routes. laravel-rust-0.1.4/src/foundation/mod.rs:607
  - docs: docs/routing.md:70
- `laravel::routing::Routing` — `pub struct Routing` — builder passed to `with_routing`. laravel-rust-http-0.1.4/src/routing/files.rs:15
- `Routing::web` — `pub fn web(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self` — routes in the `web` middleware group, no prefix. laravel-rust-http-0.1.4/src/routing/files.rs:26
- `Routing::api` — `pub fn api(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self` — `api` group, URIs prefixed `/api`. laravel-rust-http-0.1.4/src/routing/files.rs:33
  - docs: docs/routing.md:81
- `Routing::routes` — `pub fn routes(&mut self, routes: impl FnOnce(&mut Router) + 'static) -> &mut Self` — no middleware group (neither web nor api). laravel-rust-http-0.1.4/src/routing/files.rs:39
- `Routing::api_prefix` — `pub fn api_prefix(&mut self, prefix: &str) -> &mut Self` — default `/api`. laravel-rust-http-0.1.4/src/routing/files.rs:78
  - docs: docs/routing.md:84
- `Routing::health` — `pub fn health(&mut self, path: &str) -> &mut Self` — answered before any middleware; startup fails if the path hides a registered route; 200 only if boot succeeds, else 503. laravel-rust-http-0.1.4/src/routing/files.rs:72
  - docs: docs/routing.md:725
- `ApplicationBuilder::with_middleware` — `pub fn with_middleware(self, configure: impl FnOnce(&mut MiddlewareConfig, &Config) + 'static) -> Self`. laravel-rust-0.1.4/src/foundation/mod.rs:637
  - docs: docs/middleware.md:112
- Route files are plain functions `pub fn routes(route: &mut Router)`. Router is also re-exported by the prelude module (laravel-rust-0.1.4/src/prelude.rs:41). laravel-rust-0.1.4/src/routing.rs:21 docs/routing.md:35

## Router and Route
- `laravel::routing::Router` — `pub struct Router`. laravel-rust-http-0.1.4/src/routing/router.rs:65
- `Router::get` — `pub fn get<H, T>(&mut self, uri: &str, handler: H) -> &mut Route where H: Handler<T>, T: 'static`; same shape for `post` (:107), `put` (:117), `patch` (:127), `delete` (:137), `options` (:147), `any` (:157, every method). laravel-rust-http-0.1.4/src/routing/router.rs:97
  - docs: docs/routing.md:132
- `Router::on` — `pub fn on<H, T>(&mut self, methods: &[Method], uri: &str, handler: H) -> &mut Route where H: Handler<T>, T: 'static`; `Method` is `laravel::http::Method`. laravel-rust-http-0.1.4/src/routing/router.rs:171
  - docs: docs/routing.md:143
- `Router::redirect` — `pub fn redirect(&mut self, from: &str, to: &str) -> &mut Route` (302); `permanent_redirect` same signature (301). laravel-rust-http-0.1.4/src/routing/router.rs:249 laravel-rust-http-0.1.4/src/routing/router.rs:256
  - docs: docs/routing.md:155
- `Router::fallback` — `pub fn fallback<H, T>(&mut self, handler: H) -> &mut Route where H: Handler<T>, T: 'static`. laravel-rust-http-0.1.4/src/routing/router.rs:298
  - docs: docs/routing.md:629
- `Router::resource` — `pub fn resource(&mut self, name: &str, resource: Resource) -> ResourceRoutes<'_>` — what the `resource!` macro calls. laravel-rust-http-0.1.4/src/routing/router.rs:201
- `Router::view` — `pub fn view(&mut self, uri: &str, name: &str) -> &mut Route`, defined in the view module. laravel-rust-http-0.1.4/src/view/routes.rs:20
  - docs: docs/routing.md:175
- `Router::inertia` — `pub fn inertia(&mut self, uri: &str, component: &str) -> &mut crate::routing::Route`, defined in the inertia module. laravel-rust-http-0.1.4/src/inertia/mod.rs:1054
  - docs: docs/routing.md:176
- `laravel::routing::Route` — `pub struct Route`; chain on the `&mut Route` returned by `get` etc.: `middleware` — `pub fn middleware(&mut self, middleware: impl IntoMiddleware) -> &mut Self`. laravel-rust-http-0.1.4/src/routing/router.rs:537 laravel-rust-http-0.1.4/src/routing/router.rs:593
- `Route::without_middleware` — `pub fn without_middleware<M: 'static>(&mut self) -> &mut Self` — excludes by type; also `with_head(&mut self, head: Head)` (:613), `scope_bindings` (:639), `without_scoped_bindings` (:657). laravel-rust-http-0.1.4/src/routing/router.rs:620
  - docs: docs/routing.md:452
- No `name(..)` on `Route`, no named routes: a route is identified by its handler (see URL generation). Only `ResourceRoutes::name` exists (below). laravel-rust-http-0.1.4/src/routing/router.rs:537 docs/routing.md:322

## Groups
- `Router::prefix` — `pub fn prefix(&mut self, prefix: &str) -> RouteGroup<'_>`; also `domain` (:333, `&str`), `middleware` (:338, `impl IntoMiddleware`), `with_head` (:343, `Head`), `without_middleware::<M: 'static>` (:349), `scope_bindings` (:355), `without_scoped_bindings` (:361). laravel-rust-http-0.1.4/src/routing/router.rs:309
  - docs: docs/routing.md:367
- `Router::group` — `pub fn group(&mut self, routes: impl FnOnce(&mut Self))` — shortcut for a `RouteGroup` with no attributes. laravel-rust-http-0.1.4/src/routing/router.rs:373
- `RouteGroup` — `#[must_use = "a route group does nothing until `.group(..)` is called"] pub struct RouteGroup<'a>`; builder methods `prefix`, `domain`, `middleware`, `with_head`, `without_middleware`, `scope_bindings`, `without_scoped_bindings` return `Self`. laravel-rust-http-0.1.4/src/routing/router.rs:407 laravel-rust-http-0.1.4/src/routing/router.rs:419
- `RouteGroup::group` — `pub fn group(self, routes: impl FnOnce(&mut Router))` — terminal call that registers the routes. laravel-rust-http-0.1.4/src/routing/router.rs:521
  - docs: docs/routing.md:378
- `RouteGroup::domain` — `pub fn domain(mut self, domain: &str) -> Self` — domain parameters (`{account}.example.com`) come first in the extracted parameters and in the URL macro arguments. laravel-rust-http-0.1.4/src/routing/router.rs:436
  - docs: docs/routing.md:424

## Route parameters
- `laravel::routing::Params` — `pub struct Params<T>(pub T)`; `impl FromRequestParts<S> for Params<T> where T: DeserializeOwned + Send, S: Send + Sync`, `Rejection = Error`; only works inside a route's handler. laravel-rust-http-0.1.4/src/routing/params.rs:42
  - docs: docs/routing.md:197
- Forms: `Params(id): Params<u64>`, tuple `Params<(u64, u64)>`, `Params<(u16, Option<u8>)>` for `{year?}`, struct or enum. laravel-rust-http-0.1.4/src/routing/params.rs:20 docs/routing.md:231
- URI syntax: `{user}`, `{year?}` (optional, last), `{*path}`, `{post:slug}` (bind by another key). docs/routing.md:197 docs/routing.md:288
- `laravel::routing::RouteModel` — `pub trait RouteModel: Clone + Send + Sync + 'static` and `laravel::routing::Bound` — `pub struct Bound<T>(pub T)` (a `FromRequestParts` for `T: RouteModel`). laravel-rust-http-0.1.4/src/routing/model.rs:44 laravel-rust-http-0.1.4/src/routing/model.rs:102
- Request side: `Request::route` — `pub fn route(&self, name: &str) -> Option<&str>`; `route_as` — `pub fn route_as<T: DeserializeOwned>(&self, name: &str) -> Result<T>`; `current_route` — `pub fn current_route(&self) -> Option<&CurrentRoute>`; `route_is` — `pub fn route_is<H, T>(&self, handler: H) -> bool where H: RouteHandler<T>`. laravel-rust-http-0.1.4/src/routing/request.rs:66 laravel-rust-http-0.1.4/src/routing/request.rs:89 laravel-rust-http-0.1.4/src/routing/request.rs:42 laravel-rust-http-0.1.4/src/routing/request.rs:49
  - docs: docs/routing.md:657
- `laravel::routing::CurrentRoute` — `pub struct CurrentRoute`; `handler(&self) -> &str`, `uri(&self) -> &str`, `domain(&self) -> Option<&str>`, `param(&self, name: &str) -> Option<&str>`. laravel-rust-http-0.1.4/src/routing/table.rs:41 laravel-rust-http-0.1.4/src/routing/table.rs:79

## resource!
- `laravel::routing::resource` — proc macro, input parsed as a `use` tree: `resource!(photos)` or `resource!(photos::{index, show})`; registers on the variable named `route`; returns `ResourceRoutes`. laravel-rust-http-macros-0.1.4/src/lib.rs:62 laravel-rust-http-macros-0.1.4/src/resource.rs:8 laravel-rust-http-0.1.4/src/routing/mod.rs:96
  - docs: docs/routing.md:469
- Parser: only a path or `path::{names}`; a listed name that is not an action, or listed twice, is a compile error. Resource name = module path minus leading `crate`/`self`/`super`, minus everything up to the last `handlers` module, `_` to `-`; nested modules nest under under the parent resource's parameter. laravel-rust-http-macros-0.1.4/src/resource.rs:28 laravel-rust-http-macros-0.1.4/src/resource.rs:82 laravel-rust-http-0.1.4/src/routing/mod.rs:60
- `laravel::routing::Action` — `pub enum Action { Index, Create, Store, Show, Edit, Update, Destroy }` (variants as listed in the source). laravel-rust-http-0.1.4/src/routing/resource.rs:27
- `laravel::routing::Actions` — `pub trait Actions { fn into_actions(self) -> Vec<Action>; }` — accepts one `Action` or a list (`except(Action::Destroy)`, `except([Action::Create, Action::Edit])`). laravel-rust-http-0.1.4/src/routing/resource.rs:69
- `laravel::routing::Resource` — `pub struct Resource`, `Resource::new() -> Self`, per-action builders `index/create/store/show/edit/update/destroy<H, T>(self, handler: H) -> Self where H: Handler<T>, T: 'static`. laravel-rust-http-0.1.4/src/routing/resource.rs:109 laravel-rust-http-0.1.4/src/routing/resource.rs:131
- `laravel::routing::ResourceRoutes` — `pub struct ResourceRoutes<'a>`: `middleware(&mut self, middleware: impl IntoMiddleware) -> &mut Self` (:271), `middleware_for(&mut self, actions: impl Actions, middleware: impl IntoMiddleware) -> &mut Self`, `without_middleware::<M: 'static>` (:304), `without_middleware_for<M: 'static>(&mut self, actions: impl Actions) -> &mut Self`, `name(&mut self, name: &str)`, `except(&mut self, actions: impl Actions)`, `single(&mut self)`, `shallow(&mut self)`, `parameters<'n>(&mut self, names: impl IntoIterator<Item = (&'n str, &'n str)>) -> &mut Self`, `with_head`, `scope_bindings`, `without_scoped_bindings`. laravel-rust-http-0.1.4/src/routing/resource.rs:234 laravel-rust-http-0.1.4/src/routing/resource.rs:294 laravel-rust-http-0.1.4/src/routing/resource.rs:313 laravel-rust-http-0.1.4/src/routing/resource.rs:341 laravel-rust-http-0.1.4/src/routing/resource.rs:348 laravel-rust-http-0.1.4/src/routing/resource.rs:371 laravel-rust-http-0.1.4/src/routing/resource.rs:380 laravel-rust-http-0.1.4/src/routing/resource.rs:392
  - docs: docs/routing.md:534

## Handlers: arguments and return
- `laravel::routing::Handler` — `pub trait Handler<T>: Clone + Send + Sync + 'static`; implemented for `F: FnOnce($($Part,)* $Last) -> Fut + Clone + Send + Sync + 'static` with `Fut: Future<Output: IntoResponse> + Send`, 0 to 16 arguments; every argument but the last `FromRequestParts<()> + Send + 'static`, the last `FromRequest<(), M> + Send + 'static`. laravel-rust-http-0.1.4/src/routing/handler.rs:74 laravel-rust-http-0.1.4/src/routing/handler.rs:89
  - docs: docs/handlers.md:101
- Zero-argument form: `impl<F, Fut> Handler<()> for F where F: FnOnce() -> Fut + Clone + Send + Sync + 'static, Fut: Future<Output: IntoResponse> + Send`. Async closures work (see the sandbox). laravel-rust-http-0.1.4/src/routing/handler.rs:81 research/sandbox/src/lib.rs:11
- `laravel::routing::RouteHandler` — `pub trait RouteHandler<T>: 'static {}` — looser bound used for URL generation (url route and route_is); does not check arguments or return type. laravel-rust-http-0.1.4/src/routing/handler.rs:14
- Argument extractors (docs table): model `Post`, `Authenticated<User>`, `Auth<User>`, `Valid<T>`, `Query<T>`, `Request`, `Session`, `Params<T>`, `Inject<T>`, `Section<T>`, `Inertia`; any Axum extractor also works. docs/handlers.md:105 docs/handlers.md:144
- Prelude: `Authenticated`, `Inject`, `Query`, `Redirect`, `Request`, `Response`, `IntoResponse`, `Json`, `StatusCode`, `redirect`, `Params`, `Router`, `Session`, `Valid`, `route` (macro). laravel-rust-0.1.4/src/prelude.rs:36 laravel-rust-0.1.4/src/prelude.rs:49
- Return: anything `IntoResponse` (`String`, `Json<T>`, `Redirect`, `Download`, `Streamed`, `Response`, `laravel::Result<T>` of one). laravel-rust-0.1.4/src/http.rs:1 laravel-rust-http-0.1.4/src/routing/handler.rs:154
- `laravel::routing::debug_handler` — `#[proc_macro_attribute] pub fn debug_handler(args, input)`; takes no arguments (`NoArguments`), only on a function; adds compile-time checks (argument-by-argument, return type, Send future), no runtime cost. laravel-rust-http-macros-0.1.4/src/lib.rs:77 laravel-rust-http-0.1.4/src/routing/mod.rs:128
  - docs: docs/handlers.md:151
- Debug diagnostics (`__debug`): "an argument that reads the request body, such as `Valid<T>`, `ValidRequest<T>`, `Json<T>` or `Request`, must be the last argument". laravel-rust-http-0.1.4/src/routing/handler.rs:70
- `laravel::validation::Valid` — `pub struct Valid<T: ValidatesRequest>(pub T)`. laravel-rust-http-0.1.4/src/validation/mod.rs:3076

## Middleware
- `laravel::http::Middleware` — `pub trait Middleware: Send + Sync + 'static { fn handle(&self, request: Request, next: Next) -> impl Future<Output = Result<Response>> + Send; }` — attached by value. laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:48
  - docs: docs/middleware.md:36
- `laravel::http::Next` — `pub struct Next`; `pub async fn run(self, request: Request) -> Response` (not a `Result`). laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:100 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:114
  - docs: docs/middleware.md:47
- `laravel::http::middleware` — `#[proc_macro_attribute] pub fn middleware(args, input)`; no arguments (`NoArguments`). Re-exported from the http crate macros at laravel-rust-0.1.4/src/http.rs. laravel-rust-http-macros-0.1.4/src/lib.rs:87 laravel-rust-0.1.4/src/http.rs:32
- Parser: function must be `async`, no generics, no `self`; arguments must contain adjacent `Request, Next` (matched by type name `Request`, `Next`); types before them are extractors, types after are middleware parameters; must declare a return type (`Response` or `laravel::Result<Response>`). laravel-rust-http-macros-0.1.4/src/middleware.rs:8
- Generated: a struct named like the function (`#[derive(Debug, Clone, Copy, Default)] struct name;`, or tuple struct `name(P1, P2)` `#[derive(Clone)]` when there are parameters) and `impl ::laravel::http::Middleware`. Extractors run through `::laravel::http::__extract`; a rejection becomes the response. The function name is the type to attach. laravel-rust-http-macros-0.1.4/src/middleware.rs:73
  - docs: docs/middleware.md:228 docs/middleware.md:205
- `laravel::http::IntoMiddleware` — `pub trait IntoMiddleware { fn into_group(self) -> MiddlewareGroup; }` — implemented for `Middleware` values, `MiddlewareGroup`, tuples (`(A, B)`, run in listed order), and `Layer<L>`. laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:494 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:636
  - docs: docs/middleware.md:143
- `laravel::http::MiddlewareGroup` — `new() -> Self`, `with(mut self, middleware: impl IntoMiddleware) -> Self`, `append`/`prepend(&mut self, middleware: impl IntoMiddleware) -> &mut Self`, `remove<M: 'static>(&mut self) -> &mut Self`, `replace(&mut self, middleware: impl IntoMiddleware) -> &mut Self`, `contains<M: 'static>(&self) -> bool`. laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:330 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:343 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:349 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:355 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:362 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:377 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:391
- `laravel::http::MiddlewareConfig` — global group plus `web`/`api`: `append` (:777), `prepend` (:783), `replace` (:758), `remove<M: 'static>` (:769), `web(&mut self, configure: impl FnOnce(&mut MiddlewareGroup)) -> &mut Self` (:789), `api` (:795), `trust_proxies<I, S>` (:710), `trust_hosts<I, S>` (:748). laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:687
  - docs: docs/middleware.md:109 docs/middleware.md:173
- `laravel::http::layer` — `pub const fn layer<L>(layer: L) -> Layer<L>` — wraps a tower layer; its service error must be `Infallible`. laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:609 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:593
  - docs: docs/middleware.md:447
- Order: global, then `web`/`api`, then enclosing groups (outer first), then the route; within a step, order added; responses unwind in reverse. Defaults in order: trusted proxies, `SecurityHeaders`, `TrustHosts`, `HandleCors`, `SpoofMethods`, `TrimStrings`, `ConvertEmptyStringsToNull` (global); `EncryptCookies`, `StartSession`, `PreventRequestForgery` (web). docs/middleware.md:214 docs/middleware.md:269
- Built-ins in `laravel::http::middleware`: `CacheHeaders, ConvertEmptyStringsToNull, HandleCors, InvalidProxy, LimitBody, LimitUploads, SecurityHeaders, SpoofMethods, Throttle, TimedOut, Timeout, TrimStrings, TrustHosts`, `ValidateSignature`, `ValidateSignatureIgnoring`, `PreventRequestForgery`. laravel-rust-0.1.4/src/http/middleware.rs:19

## URL generation
- `laravel::prelude::route!` / `laravel::url::route!` — declarative macro `__route` (hidden, exported as `route`); `route!(handler, 42)?`, `route!(handler, key = value, ...)`; returns `laravel::Result<String>`; unmatched keys go to the query string. laravel-rust-http-0.1.4/src/url.rs:36 laravel-rust-0.1.4/src/prelude.rs:49
  - docs: docs/urls.md:35
- `laravel::url::route` — `pub fn route<H, T>(handler: H, parameters: impl RouteParams) -> Result<String> where H: RouteHandler<T>`. laravel-rust-http-0.1.4/src/routing/url.rs:50
  - docs: docs/urls.md:45
- `laravel::http::redirect!` — macro `__redirect`, `redirect!(handler, params...)` expands to `Redirect::route(handler, params)`, which is `pub fn route<H, T>(handler: H, parameters: impl RouteParams) -> Self where H: RouteHandler<T>` (not a `Result`). laravel-rust-http-0.1.4/src/url.rs:91 laravel-rust-http-0.1.4/src/routing/url.rs:357 laravel-rust-0.1.4/src/prelude.rs:36
- `laravel::url::to` — `pub fn to(path: &str) -> String`. laravel-rust-http-0.1.4/src/routing/url.rs:81
  - docs: docs/urls.md:147
- `laravel::url::RouteParam` — `pub trait RouteParam { fn to_route_param(&self) -> String; ... }` for custom parameter types; `RouteParams` (:215) is the argument-list trait. laravel-rust-http-0.1.4/src/routing/url.rs:121 laravel-rust-http-0.1.4/src/routing/url.rs:215
  - docs: docs/urls.md:98
- `laravel::url::signed_route` — `pub fn signed_route<H, T>(handler: H, parameters: impl RouteParams) -> Result<String> where H: RouteHandler<T>`; `temporary_signed_route<H, T>(handler: H, expiration: impl Into<Moment>, parameters: impl RouteParams) -> Result<String>`. laravel-rust-http-0.1.4/src/routing/signed.rs:44 laravel-rust-http-0.1.4/src/routing/signed.rs:80
  - docs: docs/urls.md:189
- `laravel::http::middleware::ValidateSignature` — `pub struct ValidateSignature`; `ValidateSignature::ignore<I, S>(parameters: I) -> ValidateSignatureIgnoring where I: IntoIterator<Item = S>, S: Into<String>`. `Request::has_valid_signature(&self) -> bool`. `InvalidSignature` is `enum { Incorrect, Expired }`. laravel-rust-http-0.1.4/src/routing/middleware.rs:26 laravel-rust-http-0.1.4/src/routing/middleware.rs:45 laravel-rust-http-0.1.4/src/routing/request.rs:143 laravel-rust-http-0.1.4/src/routing/signed.rs:264
  - docs: docs/urls.md:260

## CSRF
- `laravel::http::middleware::PreventRequestForgery` — `pub struct PreventRequestForgery` (`Debug, Clone, Default`); `new() -> Self`, `except<I, S>(mut self, paths: I) -> Self where I: IntoIterator<Item = S>` (`*` wildcard), `origin_only(mut self) -> Self` (`const`), `allow_same_site(mut self) -> Self` (`const`); implements `Middleware`. laravel-rust-http-0.1.4/src/session/forgery.rs:45 laravel-rust-http-0.1.4/src/session/forgery.rs:55 laravel-rust-http-0.1.4/src/session/forgery.rs:62 laravel-rust-http-0.1.4/src/session/forgery.rs:77 laravel-rust-http-0.1.4/src/session/forgery.rs:85
  - docs: docs/csrf.md:93
- In the `web` group by default; configure with `middleware.replace(PreventRequestForgery::new().except(["webhooks/*"]))` in `with_middleware`, or `.without_middleware::<PreventRequestForgery>()` on one route. docs/csrf.md:28 docs/csrf.md:105 docs/csrf.md:118
- Templates: `{{ csrf_field() }}`, `{{ csrf_token() }}`; header `X-XSRF-TOKEN` / `X-CSRF-TOKEN`, failure is `419`. docs/csrf.md:52 docs/csrf.md:67

## Rate limiting as route middleware
- `laravel::http::middleware::Throttle` — `pub struct Throttle` (`Debug, Clone, PartialEq, Eq`); `new(limit: Limit) -> Self`, `per_second/per_minute/per_hour/per_day(max: u32) -> Self`, `per(max: u32, span: impl Into<ZonedDateTimeArithmetic>) -> Self`, `and(mut self, limit: Limit) -> Self`, `bucket(mut self, bucket: impl Into<String>) -> Self`, `by(mut self, key: impl Into<String>) -> Self`, `global(mut self) -> Self`; implements `Middleware`. laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:42 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:58 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:84 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:117 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:124 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:152 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:168 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:176 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:215
  - docs: docs/rate-limiting.md:39
- `laravel::rate_limit::{Limit, Quota, TooManyAttempts, attempt, check, clear, hit}`. laravel-rust-0.1.4/src/rate_limit.rs:32 docs/rate-limiting.md:98

## Canonical example (`routing.md`)
Route file, docs/routing.md:55:
```rust
use crate::http::handlers::users;

pub fn routes(route: &mut Router) {
    route.get("/users", users::index);
    route.get("/users/{user}", users::show);
    route.post("/users", users::store);
}
```
Minimal working app: research/sandbox/src/lib.rs:5 (`Application::configure().with_routing(|routing, _| { routing.web(web).health("/up"); })`).

## Canonical example: middleware (`middleware.md`)
docs/middleware.md:39:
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

## Canonical example: throttle (`rate-limiting.md`)
docs/rate-limiting.md:34:
```rust
use laravel::http::middleware::Throttle;

pub fn routes(route: &mut Router) {
    route
        .post("/messages", messages::store)
        .middleware(Throttle::per_minute(60));
}
```

## Traps
- No named routes: do not write `route.get(..).name("x")` or `route("x")`; `Route` has no `name`. Links come from the handler fn (`route!(users::show, 1)?`), and only `ResourceRoutes::name` exists. laravel-rust-http-0.1.4/src/routing/router.rs:537 laravel-rust-http-0.1.4/src/routing/resource.rs:341
- A body-reading argument (`Valid<T>`, `Json<T>`, `Request`) must be the LAST handler argument and only one is allowed; all earlier ones are `FromRequestParts`. Wrong order yields the opaque "this function can't handle requests"; add `#[debug_handler]` (`laravel::routing::debug_handler`, no args). laravel-rust-http-0.1.4/src/routing/handler.rs:89 laravel-rust-http-0.1.4/src/routing/handler.rs:70
  - docs: docs/handlers.md:119
- `Params<T>` needs `T: DeserializeOwned + Send` and works only in a matched route's handler; with `Option` for `{year?}`. A value that fails to parse is a 404, not a 500. Domain parameters come first. laravel-rust-http-0.1.4/src/routing/params.rs:44
  - docs: docs/routing.md:213 docs/routing.md:424
- `#[middleware]` signature is strict: `async`, no generics, `request: Request, next: Next` adjacent (matched by the type names), return `Response` or `laravel::Result<Response>`; parameters after `next` must be `Clone`. `next.run(request).await` returns `Response`, not `Result`. laravel-rust-http-macros-0.1.4/src/middleware.rs:8 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:114 docs/middleware.md:240
- `RouteGroup` is `#[must_use]`: `route.prefix("/admin").middleware(M);` without a final `.group(|route| ..)` registers nothing. Route-level `.middleware(..)` goes after the route call, group-level before `.group`. laravel-rust-http-0.1.4/src/routing/router.rs:406 laravel-rust-http-0.1.4/src/routing/router.rs:521
- Route-level exclusion by type cannot remove global middleware (they run before routing); use `MiddlewareConfig::remove`/`replace`. Global middleware see no session or user and the current route is `None`. laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:769 docs/middleware.md:207 docs/routing.md:681
- Routes registered with `.api(..)` get the `/api` prefix automatically (`api_prefix` to change) and no `web` group: no session, no CSRF middleware. `.routes(..)` has no group at all. laravel-rust-http-0.1.4/src/routing/files.rs:85 laravel-rust-http-0.1.4/src/routing/files.rs:39
- `health(path)` runs before all middleware and fails startup if it shadows a route. laravel-rust-http-0.1.4/src/routing/files.rs:72
- `route!` and `redirect!` are macros that need the handler path, not a string; `route!` returns `Result<String>` (use `?`), `redirect!` returns a `Redirect` directly. Signed URLs read values through route params or the query extractor, not the body-validating one. laravel-rust-http-0.1.4/src/url.rs:36 laravel-rust-http-0.1.4/src/url.rs:91 docs/urls.md:236
- CSRF: only `web` group, `GET/HEAD/OPTIONS` unchecked; exempt webhooks via `PreventRequestForgery::new().except([...])` (a path pattern, no leading-slash significance) or place them in the API file. docs/csrf.md:28 docs/csrf.md:87
- `Throttle` shares a counter among routes with the same limit unless `.bucket(..)` is set; attach it after `Authenticate::via` to key by user, else IP. docs/rate-limiting.md:57 docs/rate-limiting.md:74
- Prelude exports the route and redirect macros, but `Middleware`, `Next`, `middleware` and `Method` are NOT in the prelude (import from laravel::http); debug_handler, resource and Action come from laravel::routing. laravel-rust-0.1.4/src/prelude.rs:36 laravel-rust-0.1.4/src/http.rs:32 laravel-rust-0.1.4/src/routing.rs:23

## Docs vs source
- Docs list `Throttle::handle(request, next)` as a public method; in source it is the `Middleware::handle(&self, ...)` trait method (import `Middleware` to call it). laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:215 docs/rate-limiting.md:141
- `Router::view`/`Router::inertia` are not in the router module: defined in the `view` and `inertia` modules (extension impls on `Router`). laravel-rust-http-0.1.4/src/view/routes.rs:20 laravel-rust-http-0.1.4/src/inertia/mod.rs:1054
- Undocumented in docs pages read: `Router::scope_bindings`/`without_scoped_bindings`, `ResourceRoutes::parameters`, `Resource` builder, `MiddlewareGroup::contains`/`names`. laravel-rust-http-0.1.4/src/routing/router.rs:355 laravel-rust-http-0.1.4/src/routing/resource.rs:392 laravel-rust-http-0.1.4/src/http/middleware/pipeline.rs:391
- `#[doc(hidden)]`: `__debug`, `__route`, `__redirect`, `collect`. laravel-rust-http-0.1.4/src/routing/handler.rs:68 laravel-rust-http-0.1.4/src/url.rs:35 laravel-rust-http-0.1.4/src/routing/files.rs:83
