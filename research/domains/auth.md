# Authentication and security (laravel-rust 0.1.4)

Docs pages: authentication.md, authorization.md, verification.md, encryption.md, hashing.md, passwords.md, social-login.md. Crates: laravel-rust-http-0.1.4 (`laravel_http::auth`), laravel-rust-http-macros-0.1.4, laravel-rust-core-0.1.4 (`hash`, `crypt`, `RememberToken`), laravel-rust-database-0.1.4 (`Encrypted<T>`), laravel-rust-cache-0.1.4 (`rate_limit`), laravel-rust-0.1.4 (umbrella: `auth/`, `hash.rs`, `crypt/`, `model/users.rs`).

Public paths: `laravel::auth` re-exports an explicit list (`Ability, Access, Auth, AuthConfig, Authenticatable, Authenticate, AuthenticateVia, Authenticated, Authorizable, Decision, MustVerifyEmail, PendingAttempt, PendingLogin, RedirectIfAuthenticated, RememberToken, RequestGuard, RequireVerifiedEmail, UserProvider, page, policy`) plus `Passwords, ResetPasswordEmail, EmailVerification, InvalidVerificationLink, VerificationEmail` and `laravel::auth::social`. laravel-rust-0.1.4/src/auth/mod.rs:6 laravel-rust-0.1.4/src/auth/mod.rs:12 The prelude exports only `Authenticated` and `Authorizable` from this domain; `Auth` and the reset/verification extractors need explicit imports. laravel-rust-0.1.4/src/prelude.rs:32 docs/prelude.md:40

## User model traits and derives
- `laravel::auth::Authenticatable` — `pub trait Authenticatable: Clone + Send + Sync + 'static` with `type Id`, `const LOGIN_FIELD: &'static str = "email"`, `fn auth_id(&self) -> Self::Id`, `fn auth_password(&self) -> Option<&PasswordHash>`, `fn remember_token(&self) -> Option<&str>`. laravel-rust-http-0.1.4/src/auth/mod.rs:257 laravel-rust-http-0.1.4/src/auth/mod.rs:264 laravel-rust-http-0.1.4/src/auth/mod.rs:274 laravel-rust-http-0.1.4/src/auth/mod.rs:277
- `#[derive(Authenticatable)]` — `#[proc_macro_derive(Authenticatable, attributes(auth))]`; finds each field by `#[auth(..)]` or by name: roles `id`, `password`, `remember_token`, `username`, `email`, `email_verified_at` (any other ident errors "expected `id`, `password`, ..."); one field per role; named-field structs only; no generics. laravel-rust-http-macros-0.1.4/src/lib.rs:22 laravel-rust-http-macros-0.1.4/src/authenticatable.rs:278 laravel-rust-http-macros-0.1.4/src/authenticatable.rs:85 laravel-rust-http-macros-0.1.4/src/authenticatable.rs:234 docs/authentication.md:50 docs/authentication.md:67
- Field types: password is `PasswordHash` or `Option<PasswordHash>`; remember token is `RememberToken` or `Option<RememberToken>`. laravel-rust-http-0.1.4/src/auth/mod.rs:839 laravel-rust-http-0.1.4/src/auth/mod.rs:870 docs/authentication.md:57
- `#[auth(username)]` sets `LOGIN_FIELD` (the form field a failed `attempt` reports on) and the column `model::Users` looks the login up by. laravel-rust-http-0.1.4/src/auth/mod.rs:264 docs/authentication.md:67
- `laravel::auth::RememberToken` — `pub struct RememberToken(#[doc(hidden)] pub String)`; `as_str(&self) -> &str`; `Debug` is redacted, no `Serialize`. laravel-rust-core-0.1.4/src/auth/remember_token.rs:20 laravel-rust-core-0.1.4/src/auth/remember_token.rs:25 docs/authentication.md:65
- `laravel::auth::MustVerifyEmail` — `pub trait MustVerifyEmail: Authenticatable + super::__private::DerivedMustVerifyEmail` with `fn email_for_verification(&self) -> &str` and `fn has_verified_email(&self) -> bool`; derive `#[proc_macro_derive(MustVerifyEmail, attributes(auth))]` reads `email` and `email_verified_at` (an `Option` of `Timestamp`, `civil::DateTime` or `ZonedDateTime`, or a `bool`). laravel-rust-http-0.1.4/src/auth/verification.rs:58 laravel-rust-http-macros-0.1.4/src/lib.rs:27 laravel-rust-http-0.1.4/src/auth/mod.rs:905 docs/verification.md:22
- `laravel::auth::UserProvider` — `pub trait UserProvider: Send + Sync + 'static` with `type User: Authenticatable`, `find`, `find_for_login(&self, login: &str) -> impl Future<Output = Result<Option<Self::User>>> + Send`, `update_password(&self, user: &Self::User, password: &PasswordHash)`, `update_remember_token(&self, user: &Self::User, token: &str)`, and a defaulted `mark_email_as_verified` that errors unless overridden. Implement it on a container service for non-model users. laravel-rust-http-0.1.4/src/auth/mod.rs:336 laravel-rust-http-0.1.4/src/auth/mod.rs:363 laravel-rust-http-0.1.4/src/auth/mod.rs:377 laravel-rust-http-0.1.4/src/auth/mod.rs:418
- `laravel::model::Users<M>` — `pub struct Users<M>(PhantomData<fn() -> M>)`; provider for `M: Model + Authenticatable<Id = <M as Model>::Key> + DerivedAuthenticatable` (so only a derived model). No filtering of suspended users. Needs a `database*` feature. laravel-rust-0.1.4/src/model/users.rs:78 laravel-rust-0.1.4/src/model/mod.rs:640 docs/authentication.md:101

## Guard registration and pages
- `Application::configure().with_auth(..)` — `pub fn with_auth(self, configure: impl FnOnce(&mut crate::auth::AuthConfig, &Config) + 'static) -> Self`. laravel-rust-0.1.4/src/foundation/mod.rs:567 docs/authentication.md:96
- `AuthConfig::session` — `pub fn session<P: UserProvider>(&mut self) -> &mut Self`; panics if a session guard is already registered (one per application). Enables email verification when the user type derives `MustVerifyEmail`. laravel-rust-http-0.1.4/src/auth/mod.rs:525 docs/authentication.md:103
- `AuthConfig::discover` — `pub fn discover(&mut self, crate_name: &str) -> &mut Self` — adds `#[page]` handlers from another crate (the app crate is added automatically). laravel-rust-http-0.1.4/src/auth/mod.rs:551
- `#[laravel::auth::page(..)]` — `pub use laravel_rust_http_macros::auth_page as page`; one ident among `login`, `reset_password`, `home`, `verification_notice`, `verify_email`; the handler must be a safe `async fn` without generics. Startup checks the routes: `reset_password` needs a `{token}` parameter, `verify_email` needs `{id}` and `{hash}`. laravel-rust-http-0.1.4/src/auth/mod.rs:156 laravel-rust-http-macros-0.1.4/src/auth_page.rs:7 laravel-rust-http-0.1.4/src/auth/pages.rs:37 docs/authentication.md:123
- `Redirect::intended` — `pub fn intended<H, T>(fallback: H, parameters: impl RouteParams) -> Self where H: RouteHandler<T>`; panics outside an application context. laravel-rust-http-0.1.4/src/auth/redirect.rs:29

## Extractors: `Auth<U>`, `Authenticated<U>`, request methods
- `laravel::auth::Auth<U>` — `pub struct Auth<U: Authenticatable>(Arc<State<U>>)`, `FromRequestParts`; loads the user once per request (session, else remember cookie). laravel-rust-http-0.1.4/src/auth/guard.rs:178 laravel-rust-http-0.1.4/src/auth/guard.rs:244 docs/authentication.md:345
- `auth.user()` — `pub async fn user(&self) -> Result<Option<U>>`; `id()` — `pub async fn id(&self) -> Result<Option<U::Id>>`; `check()` — `pub async fn check(&self) -> Result<bool>`. laravel-rust-http-0.1.4/src/auth/guard.rs:377 laravel-rust-http-0.1.4/src/auth/guard.rs:397 laravel-rust-http-0.1.4/src/auth/guard.rs:406
- `auth.attempt(..)` — `pub fn attempt<'a>(&'a self, login: &'a str, password: &'a Password) -> PendingAttempt<'a, U>`; await it for `Result<U>`; `.remember(bool)`. A failure is a validation error on `LOGIN_FIELD`. laravel-rust-http-0.1.4/src/auth/guard.rs:510 laravel-rust-http-0.1.4/src/auth/guard.rs:820 laravel-rust-http-0.1.4/src/auth/guard.rs:826 docs/authentication.md:165
- `auth.login(..)` — `pub fn login<'a>(&'a self, user: &'a U) -> PendingLogin<'a, U>`; await it for `Result<()>`; `.remember(bool)`: `true` sets the encrypted `remember_web` cookie for 400 days. laravel-rust-http-0.1.4/src/auth/guard.rs:484 laravel-rust-http-0.1.4/src/auth/guard.rs:782 laravel-rust-http-0.1.4/src/auth/guard.rs:788 docs/authentication.md:211
- `auth.validate(..)` — `pub async fn validate(&self, login: &str, password: &Password) -> Result<Option<U>>` — checks credentials without logging in (and rehashes); `auth.check_password(&self, password: &Password) -> Result<bool>`. laravel-rust-http-0.1.4/src/auth/guard.rs:449 laravel-rust-http-0.1.4/src/auth/guard.rs:559
- `auth.logout()` — `pub async fn logout(&self) -> Result<()>`; `auth.update_password(..)` — `pub async fn update_password(&self, password: &Password) -> Result<()>` (hashes, stores, keeps the current device logged in). laravel-rust-http-0.1.4/src/auth/guard.rs:528 laravel-rust-http-0.1.4/src/auth/guard.rs:590 docs/authentication.md:394 docs/authentication.md:446
- `Auth::can` / `Auth::authorize` — `pub async fn can<Args: Send, M>(&self, ability: impl Ability<U, Args, M>, args: Args) -> Result<bool>`; `authorize` returns `Result<()>`. laravel-rust-http-0.1.4/src/auth/guard.rs:417 laravel-rust-http-0.1.4/src/auth/guard.rs:429
- `laravel::auth::Authenticated<U>` — `pub struct Authenticated<U>(pub U)`, derefs to `U`, `FromRequestParts`; rejects a guest (redirect to the login page, `401` for JSON). Works as `Authenticated(user): Authenticated<User>`. laravel-rust-http-0.1.4/src/auth/guard.rs:283 laravel-rust-http-0.1.4/src/auth/guard.rs:293 docs/authentication.md:289
- `request.user::<U>()` — `pub async fn user<U: Authenticatable>(&self) -> Result<Option<U>>`; `request.authenticated()` — `pub async fn authenticated(&self) -> Result<bool>`; `request.can::<U, ..>(ability, args)` and `request.authorize::<U, ..>(ability, args)` (a guest gets `403` unless the ability takes `Option<&User>`). laravel-rust-http-0.1.4/src/auth/request.rs:27 laravel-rust-http-0.1.4/src/auth/request.rs:46 laravel-rust-http-0.1.4/src/auth/request.rs:68 laravel-rust-http-0.1.4/src/auth/request.rs:84 docs/authentication.md:327
- Session-less routes: `login`, `attempt`, `logout`, `update_password`, `validate` fail with a `500` where the route has no session guard for `U` (any api route, any route behind `Authenticate::via`). laravel-rust-http-0.1.4/src/auth/guard.rs:440 docs/authentication.md:527

## Middleware and request guards
- `laravel::auth::Authenticate` — `pub struct Authenticate;` unit middleware, `route.get(..).middleware(Authenticate)`; guest gets a redirect to the `login` page (remembering a `GET` URL for `Redirect::intended`) or `401` for JSON or when no login page is marked. laravel-rust-http-0.1.4/src/auth/middleware.rs:29 laravel-rust-http-0.1.4/src/auth/middleware.rs:45 docs/authentication.md:367
- `Authenticate::via` — `pub fn via<G: RequestGuard>() -> AuthenticateVia<G>`; `AuthenticateVia<G>` is a `Middleware` that runs the guard instead of the session. laravel-rust-http-0.1.4/src/auth/middleware.rs:127 laravel-rust-http-0.1.4/src/auth/middleware.rs:133 docs/authentication.md:512
- `laravel::auth::RequestGuard` — `pub trait RequestGuard: Send + Sync + 'static` with `type User: Authenticatable` and `fn user(&self, request: &Request) -> impl Future<Output = Result<Option<Self::User>>> + Send`; implement it on a `#[singleton]` struct. laravel-rust-http-0.1.4/src/auth/mod.rs:490 docs/authentication.md:492
- `laravel::auth::RedirectIfAuthenticated` — `pub struct RedirectIfAuthenticated;` redirects session-logged-in users to the `home` page, else `/`. laravel-rust-http-0.1.4/src/auth/middleware.rs:165 docs/authentication.md:372
- `laravel::auth::RequireVerifiedEmail` — `pub struct RequireVerifiedEmail;` goes to the `verification_notice` page (`GET` remembered), `403` for JSON or with no notice page; passes everyone when the user type has no `MustVerifyEmail`. Put it after `Authenticate`. laravel-rust-http-0.1.4/src/auth/middleware.rs:203 laravel-rust-http-0.1.4/src/auth/middleware.rs:215 docs/verification.md:215
- `laravel::http::middleware::Throttle` — `pub struct Throttle`; `per_minute(max: u32)`, `bucket(mut self, bucket: impl Into<String>)` (used for verification resend). laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:42 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:84 laravel-rust-http-0.1.4/src/http/middleware/throttle.rs:152 docs/verification.md:62
- `laravel::rate_limit` — `pub use laravel_cache::rate_limit::{Limit, Quota, TooManyAttempts, attempt, check, clear, hit}`; `check(key: &str, limit: Limit) -> Result<Result<Quota, TooManyAttempts>>`, `hit(key: &str, limit: Limit) -> Result<()>`, `clear(key: &str) -> Result<()>`, `Limit::per_minute(max: u32)` (a `const fn`). Login throttling is hand-written with these. laravel-rust-0.1.4/src/rate_limit.rs:3 laravel-rust-cache-0.1.4/src/rate_limit.rs:210 laravel-rust-cache-0.1.4/src/rate_limit.rs:224 laravel-rust-cache-0.1.4/src/rate_limit.rs:239 laravel-rust-cache-0.1.4/src/rate_limit.rs:49 docs/authentication.md:187

## Authorization: policies, gates
- `#[policy]` — `#[proc_macro_attribute] pub fn policy`, no arguments (`NoArguments`), goes on an inherent, non-generic `impl`; every fn is an ability, so helpers go in a separate `impl`. Abilities take `&User` or `Option<&User>` first, at most `MAX_ARGUMENTS` = 3 more, no `self`, no generics; all abilities in one block check the same user type. laravel-rust-http-macros-0.1.4/src/lib.rs:87 laravel-rust-http-macros-0.1.4/src/policy.rs:10 laravel-rust-http-macros-0.1.4/src/policy.rs:16 laravel-rust-http-macros-0.1.4/src/policy.rs:140 docs/authorization.md:34 docs/authorization.md:342
- `before` — a plain (not async, not generic) fn taking `&User`, optionally `&str` ability name, returning `Option<bool>`; skipped for guests. laravel-rust-http-macros-0.1.4/src/policy.rs:83 laravel-rust-http-macros-0.1.4/src/policy.rs:89 docs/authorization.md:201 docs/authorization.md:215
- `laravel::auth::Decision` — `pub trait Decision: Send`; a policy method returns `bool`, `Access`, or a `laravel::Result` of either (async allowed). laravel-rust-http-0.1.4/src/auth/policy.rs:99 docs/authorization.md:246
- `laravel::auth::Access` — `pub struct Access(Option<Denial>)`; `allow() -> Self`, `deny(message: impl Into<String>) -> Self`, `deny_with_status(status: impl IntoStatusCode) -> Self`, `deny_as_not_found() -> Self`, `allowed(&self) -> bool`, `authorize(self) -> Result<()>`. laravel-rust-http-0.1.4/src/auth/policy.rs:31 laravel-rust-http-0.1.4/src/auth/policy.rs:43 laravel-rust-http-0.1.4/src/auth/policy.rs:48 laravel-rust-http-0.1.4/src/auth/policy.rs:57 laravel-rust-http-0.1.4/src/auth/policy.rs:62 laravel-rust-http-0.1.4/src/auth/policy.rs:67 laravel-rust-http-0.1.4/src/auth/policy.rs:78 docs/authorization.md:106
- `laravel::auth::Ability` — `pub trait Ability<U, Args, M>: Copy + Send + Sync`; `fn check(self, user: Option<&U>, args: Args) -> impl Future<Output = Result<Access>> + Send`. This is what `PostPolicy::update` (a path to the fn) is passed as. laravel-rust-http-0.1.4/src/auth/policy.rs:158
- `laravel::auth::Authorizable` — `pub trait Authorizable: Sized + Sync` with `fn can<Args: Send, M>(&self, ability: impl Ability<Self, Args, M>, args: Args) -> impl Future<Output = Result<bool>> + Send` and `fn authorize<..>(..) -> impl Future<Output = Result<()>> + Send`; blanket `impl<U: Authenticatable> Authorizable for U`; in the prelude. Denial is `Ok(false)` for `can`, a `403` error for `authorize`. Args are `()`, one value, or a tuple. laravel-rust-http-0.1.4/src/auth/policy.rs:309 laravel-rust-http-0.1.4/src/auth/policy.rs:331 laravel-rust-http-0.1.4/src/auth/policy.rs:340 docs/authorization.md:282 docs/authorization.md:359
- `impl Authorizable for Team {}` lets a non-user type be the actor. docs/authorization.md:404
- Form authorization: `#[validate(authorize(PostPolicy::update, route("post")))]`, see domains/requests.md (validation macros). docs/authorization.md:377

## Email verification
- `laravel::auth::EmailVerification<U>` — `pub struct EmailVerification<U: MustVerifyEmail>`, `FromRequestParts`; `send_link(&self, user: &U) -> Result<()> where for<'a> &'a U: Into<Address>` (queues a `VerificationEmail`, link valid 60 minutes, no-op if verified), `url(&self, user: &U) -> Result<String>`, `verify(&self) -> Result<U>`. laravel-rust-0.1.4/src/auth/verification.rs:83 laravel-rust-0.1.4/src/auth/verification.rs:96 laravel-rust-0.1.4/src/auth/verification.rs:123 laravel-rust-0.1.4/src/auth/verification.rs:144 laravel-rust-0.1.4/src/auth/verification.rs:177 docs/verification.md:127
- `InvalidVerificationLink` — `pub struct InvalidVerificationLink;` ("This verification link is invalid."); the bad-signature case is `laravel::url::InvalidSignature`; both `403`, catchable with `error.is::<T>()`. laravel-rust-0.1.4/src/auth/verification.rs:38 docs/verification.md:191 docs/verification.md:196
- `VerificationEmail` — `pub struct VerificationEmail { pub url: String }`, default `Mailable`; template override `resources/views/vendor/laravel/auth/verify-email.html`. laravel-rust-0.1.4/src/auth/verification.rs:213 docs/verification.md:275
- Routes are yours: GET /verify-email (notice), POST /verify-email (resend, behind `Throttle`), GET /verify-email/{id}/{hash} (`verify_email` page). docs/verification.md:57 docs/verification.md:73
- `user.has_verified_email()` comes from `MustVerifyEmail`. laravel-rust-http-0.1.4/src/auth/verification.rs:58
- `impl From<&User> for Address` is required for `mail::to(&user)`. docs/verification.md:44

## Password reset
- `laravel::auth::Passwords<U>` — `pub struct Passwords<U: Authenticatable>`, `FromRequestParts`. laravel-rust-0.1.4/src/auth/passwords.rs:84 laravel-rust-0.1.4/src/auth/passwords.rs:108
- `send_reset_link` — `pub async fn send_reset_link(&self, email: &str) -> Result<()> where for<'a> &'a U: Into<Address>`; sends nothing (same outcome) for an unknown email or within 60 seconds of the last link. laravel-rust-0.1.4/src/auth/passwords.rs:151 laravel-rust-0.1.4/src/auth/passwords.rs:29 docs/passwords.md:91
- `send_reset_link_with` — `pub async fn send_reset_link_with<F, Fut>(&self, email: &str, send: F) -> Result<()> where F: FnOnce(U, String) -> Fut + Send, Fut: Future<Output = Result<()>> + Send`. laravel-rust-0.1.4/src/auth/passwords.rs:188 docs/passwords.md:204
- `validate` — `pub async fn validate(&self, email: &str, token: &str) -> Result<Option<U>>` (does not consume the token); `reset` — `pub async fn reset(&self, email: &str, token: &str, password: &Password) -> Result<U>` (single-use, 60 minutes, error "This password reset token is invalid."; does not log in). laravel-rust-0.1.4/src/auth/passwords.rs:235 laravel-rust-0.1.4/src/auth/passwords.rs:268 laravel-rust-0.1.4/src/auth/passwords.rs:35 docs/passwords.md:151
- `ResetPasswordEmail` — `pub struct ResetPasswordEmail { pub url: String, pub token: String }`, default `Mailable`. laravel-rust-0.1.4/src/auth/passwords.rs:303 docs/passwords.md:204
- Tokens live in the default cache store (every server must share it) and the email is queued: needs a running queue worker. laravel-rust-0.1.4/src/auth/passwords.rs:76 docs/passwords.md:35

## Hashing
- `laravel::hash::make` — `pub async fn make(password: impl AsRef<str>) -> crate::Result<PasswordHash>`; panics outside an application context; `500` when hashing cannot run; rejects over `MAX_PASSWORD_BYTES` (72). laravel-rust-core-0.1.4/src/hash/mod.rs:58 laravel-rust-core-0.1.4/src/hash/mod.rs:33 docs/hashing.md:54
- `hash::check` — `pub async fn check(password: impl AsRef<str>, hash: impl AsRef<str>) -> bool` (plain first); `hash::needs_rehash` — `pub fn needs_rehash(hash: impl AsRef<str>) -> bool` (not async). laravel-rust-core-0.1.4/src/hash/mod.rs:90 laravel-rust-core-0.1.4/src/hash/mod.rs:122 docs/hashing.md:95 docs/hashing.md:110
- `laravel::hash::Password` — `pub struct Password(String)`; `Deserialize`, `From<String>`, `From<&str>`, `AsRef<str>`, `as_str()`, redacted `Debug`; use as the form field type. laravel-rust-core-0.1.4/src/hash/mod.rs:266 laravel-rust-core-0.1.4/src/hash/mod.rs:313 laravel-rust-core-0.1.4/src/hash/mod.rs:319 laravel-rust-core-0.1.4/src/hash/mod.rs:325 docs/hashing.md:65
- `laravel::hash::PasswordHash` — `pub struct PasswordHash(#[doc(hidden)] pub String)`; `as_str(&self) -> &str`, `into_string(self) -> String`, `AsRef<str>`; no `Serialize`. laravel-rust-core-0.1.4/src/hash/mod.rs:191 laravel-rust-core-0.1.4/src/hash/mod.rs:196 laravel-rust-core-0.1.4/src/hash/mod.rs:202 docs/hashing.md:74
- `laravel::hash::PasswordTooLong` — `pub struct PasswordTooLong;` ("The password may not be longer than 72 bytes."). laravel-rust-core-0.1.4/src/hash/mod.rs:174
- `BCRYPT_ROUNDS` env: accepted range 4..=31 (`valid_rounds`), an invalid value stops the application starting; default 12. laravel-rust-core-0.1.4/src/hash/mod.rs:13 laravel-rust-core-0.1.4/src/config/hashing.rs:21 docs/hashing.md:21
- Validation: `laravel::validation::PasswordRule` — `pub struct PasswordRule` with `const fn min(min: usize)`, `max`, `letters`, `mixed_case`, `numbers`, `symbols`, and `message(self, message: impl Into<String>) -> super::Rule`. laravel-rust-http-0.1.4/src/validation/passwords.rs:43 laravel-rust-http-0.1.4/src/validation/passwords.rs:62 laravel-rust-http-0.1.4/src/validation/passwords.rs:110 laravel-rust-0.1.4/src/validation/mod.rs:145 docs/validation.md:1381

## Encryption
- `laravel::crypt::encrypt_string` — `pub fn encrypt_string(value: &str) -> crate::Result<String>`; `decrypt_string` — `pub fn decrypt_string(payload: &str) -> crate::Result<String>`. laravel-rust-core-0.1.4/src/crypt/mod.rs:33 laravel-rust-core-0.1.4/src/crypt/mod.rs:51 docs/encryption.md:83 docs/encryption.md:105
- `crypt::encrypt` — `pub fn encrypt<T: Serialize>(value: T) -> crate::Result<String>`; `crypt::decrypt` — `pub fn decrypt<T: DeserializeOwned>(payload: &str) -> crate::Result<T>` (name the target type). laravel-rust-core-0.1.4/src/crypt/mod.rs:68 laravel-rust-core-0.1.4/src/crypt/mod.rs:84 docs/encryption.md:136
- `laravel::crypt::{Cipher, Encrypter, KeyError, EncryptError, DecryptError}` — `pub enum Cipher` (`Aes128Cbc`, `Aes256Cbc`, `Aes128Gcm`, `Aes256Gcm`); `Encrypter::new(key: impl AsRef<[u8]>, cipher: Cipher) -> Result<Self, KeyError>`; `Encrypter::generate_key(Cipher)`. laravel-rust-core-0.1.4/src/crypt/mod.rs:106 laravel-rust-core-0.1.4/src/crypt/mod.rs:188 laravel-rust-core-0.1.4/src/crypt/mod.rs:211 laravel-rust-0.1.4/src/crypt/mod.rs:11
- `laravel::crypt::Encrypted<T>` — `pub struct Encrypted<T>`; `into_inner(self) -> T`, `uses_previous_key(&self) -> bool`; model field type; `Encryptable` is the bound (implemented for `String`, `Vec`, maps, `serde_json::Value`, `db::Json` types and `social::Token`). Gated on feature `database`. laravel-rust-database-0.1.4/src/crypt/encrypted.rs:77 laravel-rust-database-0.1.4/src/crypt/encrypted.rs:99 laravel-rust-database-0.1.4/src/crypt/encrypted.rs:107 laravel-rust-database-0.1.4/src/crypt/encrypted.rs:150 laravel-rust-0.1.4/src/crypt/mod.rs:16 docs/encryption.md:157 docs/encryption.md:292
- Config: `APP_KEY` (`Option<String>`), `APP_PREVIOUS_KEYS` (comma separated), `APP_CIPHER` (default `Cipher::Aes256Cbc`); `laravel key:generate` (refuses to replace a key without the force flag). laravel-rust-core-0.1.4/src/config/app.rs:33 laravel-rust-core-0.1.4/src/config/app.rs:37 laravel-rust-core-0.1.4/src/config/app.rs:40 docs/encryption.md:25 docs/encryption.md:33

## Social login
- Module `laravel::auth::social`; no Cargo feature gates it. `laravel::auth::social::Provider` — `pub struct Provider(Cow<'static, str>)` (`serde(transparent)`), consts `GOOGLE`, `GITHUB`, `MICROSOFT`, `new(name: impl Into<Cow<'static, str>>) -> Self`, `as_str(&self) -> &str`. laravel-rust-0.1.4/src/auth/social/mod.rs:84 laravel-rust-0.1.4/src/auth/social/mod.rs:88 laravel-rust-0.1.4/src/auth/social/mod.rs:95 laravel-rust-0.1.4/src/auth/social/mod.rs:101 docs/social-login.md:165
- `social::redirect` — `pub fn redirect(provider: impl Into<Provider>) -> crate::Result<Redirect>`; `social::provider` — `pub fn provider(provider: impl Into<Provider>) -> PendingRedirect` with `scopes<S: Into<String>>(mut self, scopes: impl IntoIterator<Item = S>) -> Self`, `with<K: Into<String>, V: Into<String>>(mut self, parameters: impl IntoIterator<Item = (K, V)>) -> Self` (panics on a reserved parameter such as `state`, `scope`, `client_id`), `redirect(self) -> crate::Result<Redirect>`. laravel-rust-0.1.4/src/auth/social/mod.rs:308 laravel-rust-0.1.4/src/auth/social/mod.rs:324 laravel-rust-0.1.4/src/auth/social/mod.rs:343 laravel-rust-0.1.4/src/auth/social/mod.rs:355 laravel-rust-0.1.4/src/auth/social/mod.rs:379 docs/social-login.md:292
- `social::user` — `pub async fn user(provider: impl Into<Provider>) -> Result<User, Error>`; panics outside an application context or on a request with no session (`web` group only). laravel-rust-0.1.4/src/auth/social/mod.rs:463 laravel-rust-0.1.4/src/auth/social/mod.rs:455 docs/social-login.md:199
- `social::User` — `pub struct User { provider, id: String, name, nickname, email: Option<Email>, avatar, token: Token, raw: serde_json::Value }`; `verified_email(&self) -> Option<&str>`. `Email { address: String, verified: bool }`; `Token { access: String, refresh: Option<String>, expires_at: Option<Timestamp>, scopes: Vec<String> }` (`Serialize`/`Deserialize`; storable in an encrypted column, docs/social-login.md:333). laravel-rust-0.1.4/src/auth/social/mod.rs:182 laravel-rust-0.1.4/src/auth/social/mod.rs:207 laravel-rust-0.1.4/src/auth/social/mod.rs:217 laravel-rust-0.1.4/src/auth/social/mod.rs:227 docs/social-login.md:309 docs/social-login.md:333
- `social::Error` — `NotConfigured(Provider)` `404`, `UnknownProvider(Provider)` `404`, `Denied` `403`, `InvalidState` `403`, `Provider(String)` `502`; derives `crate::errors::Status`. laravel-rust-0.1.4/src/auth/social/mod.rs:266 docs/social-login.md:280
- Custom providers: `pub trait Driver: Send + Sync + 'static` with `authorize_url(&self) -> String`, `token_url(&self) -> String`, `scopes(&self) -> &[&str]`, `user(&self, tokens: &Tokens<'_>) -> impl Future<Output = Result<Profile, Error>> + Send`; `Drivers::extend<D, F>(&mut self, name: impl Into<Provider>, factory: F) -> &mut Self where D: Driver, F: FnOnce(&Config) -> D + Send + Sync + 'static`, reached as `app.social()`. laravel-rust-0.1.4/src/auth/social/drivers.rs:47 laravel-rust-0.1.4/src/auth/social/drivers.rs:150 laravel-rust-0.1.4/src/container/registrar.rs:316 docs/social-login.md:390 docs/social-login.md:434
- `Tokens<'a>`: `access_token(&self) -> &str`, `id_token(&self) -> Result<Value, Error>` (checks `aud`), `user_info(&self, url: impl Into<String>) -> Result<Profile, Error>`; `Profile { id: String, name, nickname, email: Option<Email>, avatar, raw: Value }`. laravel-rust-0.1.4/src/auth/social/drivers.rs:230 laravel-rust-0.1.4/src/auth/social/drivers.rs:247 laravel-rust-0.1.4/src/auth/social/drivers.rs:261 laravel-rust-0.1.4/src/auth/social/drivers.rs:299 laravel-rust-0.1.4/src/auth/social/drivers.rs:342 docs/social-login.md:464
- Testing: `social::fake() -> SocialFake` with `with(self, provider: impl Into<Provider>, user: impl Into<User>) -> Self`, `denied(self, provider: impl Into<Provider>) -> Self`, `assert_redirected`; `social::User::fake(id)` returns `FakeUser` with `name`, `raw`, `verified_email(address)`, `unverified_email(address)`. laravel-rust-0.1.4/src/auth/social/fake.rs:36 laravel-rust-0.1.4/src/auth/social/fake.rs:53 laravel-rust-0.1.4/src/auth/social/fake.rs:65 laravel-rust-0.1.4/src/auth/social/fake.rs:110 laravel-rust-0.1.4/src/auth/social/fake.rs:144 docs/social-login.md:523
- Env: `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `GOOGLE_REDIRECT_URI` (and the GITHUB_/MICROSOFT_ equivalents) (callback default `/auth/{provider}/callback`), `GITHUB_URL`, `MICROSOFT_TENANT`. docs/social-login.md:33 docs/social-login.md:44 docs/social-login.md:62 docs/social-login.md:73

## Testing helpers
- `TestRequest::acting_as` — `pub fn acting_as<U: crate::auth::Authenticatable>(mut self, user: &U) -> Self`; `TestResponse::assert_authenticated(&self) -> &Self`, `assert_guest(&self) -> &Self`, `assert_authenticated_as<U: crate::auth::Authenticatable>(&self, user: &U) -> &Self` (panic when the route has no session); `with_cookies_from(mut self, response: &TestResponse) -> Self`. laravel-rust-0.1.4/src/testing/request.rs:384 laravel-rust-0.1.4/src/testing/response.rs:1741 laravel-rust-0.1.4/src/testing/response.rs:1758 laravel-rust-0.1.4/src/testing/response.rs:1776 laravel-rust-0.1.4/src/testing/request.rs:263 docs/authentication.md:532 docs/authentication.md:583

## Canonical example: login (`authentication.md`)
Docs/authentication.md:156-159:
```rust
pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).remember(form.remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
```

## Canonical example: policy (`authorization.md`)
Docs/authorization.md:45-50 and :282:
```rust
#[policy]
impl PostPolicy {
    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }
```
```rust
    user.authorize(PostPolicy::update, &post).await?;
```

## Canonical example: verify email (`verification.md`)
Docs/verification.md:170-174:
```rust
#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(dashboard::show, ()).with("status", "Your email is verified."))
```

## Canonical example: encrypt a string (`encryption.md`)
Docs/encryption.md:83-85:
```rust
    let github_token = crypt::encrypt_string(&form.token)?;

    update!(user { github_token: Some(github_token) }).await?;
```

## Canonical example: hash a password (`hashing.md`)
Docs/hashing.md:54-56:
```rust
    let password = hash::make(&form.password).await?;

    create!(User { name: &form.name, email: &form.email, password }).await?;
```

## Canonical example: send reset link (`passwords.md`)
Docs/passwords.md:78-88:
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

## Canonical example: social redirect (`social-login.md`)
Docs/social-login.md:165-167:
```rust
pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}
```

## Traps
- `Auth` is not in the prelude (only `Authenticated`, `Authorizable`): import `laravel::auth::{Auth, ..}`; same for the reset and verification extractors. laravel-rust-0.1.4/src/prelude.rs:32
- `attempt`, `validate`, `update_password` take `&Password`, not `&str`/`&String`: declare the form field as `laravel::hash::Password`. laravel-rust-http-0.1.4/src/auth/guard.rs:510 laravel-rust-core-0.1.4/src/hash/mod.rs:266
- `attempt(..)` and `login(..)` return `PendingAttempt`/`PendingLogin`, run only when `.await`ed (`IntoFuture`); `.remember(..)` goes before the await. laravel-rust-http-0.1.4/src/auth/guard.rs:788 laravel-rust-http-0.1.4/src/auth/guard.rs:826
- One session guard per app: a second `auth.session::<..>()` panics; extra user types or API keys need a `RequestGuard` with `Authenticate::via`, and then session methods such as login and attempt return `500`. laravel-rust-http-0.1.4/src/auth/mod.rs:525 docs/authentication.md:103 docs/authentication.md:527
- `PasswordHash` and `RememberToken` (and encrypted columns) have no `Serialize`: the `#[model]` struct compiles only with `#[serde(skip)]` on them. laravel-rust-http-0.1.4/src/auth/mod.rs:839 docs/authentication.md:65 docs/encryption.md:170
- `model::Users<M>` does not exclude suspended accounts: a custom `UserProvider::find` returning `None` logs the user out each request; checking only at login leaves existing sessions valid. laravel-rust-0.1.4/src/model/users.rs:78 laravel-rust-http-0.1.4/src/auth/mod.rs:336 docs/authentication.md:101
- The `home`/`login`/`verification_notice` pages must be marked with `#[page(..)]` or guests get `401`, not a redirect; `reset_password` and `verify_email` routes need `{token}` / `{id}` `{hash}` params or startup fails. laravel-rust-http-0.1.4/src/auth/pages.rs:37 laravel-rust-http-0.1.4/src/auth/middleware.rs:45 docs/authentication.md:123
- `Passwords::reset` does not log the user in, and `Passwords::validate` does not consume the token. laravel-rust-0.1.4/src/auth/passwords.rs:235 laravel-rust-0.1.4/src/auth/passwords.rs:268 docs/passwords.md:151
- `send_reset_link`/`send_link` need `for<'a> &'a U: Into<Address>` (write `impl From<&User> for Address`), a queue worker, and (reset) a shared cache store. laravel-rust-0.1.4/src/auth/passwords.rs:151 laravel-rust-0.1.4/src/auth/verification.rs:123 docs/passwords.md:25 docs/passwords.md:35
- Policy methods taking `&User` never run for guests (auto-denied); use `Option<&User>`. A policy `Err` is a `500`. At most three extra arguments, no `self`, no `async` `before`. laravel-rust-http-macros-0.1.4/src/policy.rs:140 laravel-rust-http-macros-0.1.4/src/policy.rs:89 docs/authorization.md:180 docs/authorization.md:262
- Pass `()` for an ability with no argument and a tuple for two or three; a bare value for one. laravel-rust-http-0.1.4/src/auth/policy.rs:158 docs/authorization.md:359
- Encrypted columns cannot be filtered or compared, only `is_null()`; changing `APP_CIPHER` makes old ciphertext unreadable even with `APP_PREVIOUS_KEYS`. docs/encryption.md:33 docs/encryption.md:268
- `Encrypted<T>` and `Encryptable` exist only with feature `database`; `encrypt`/`decrypt` do not need it. laravel-rust-0.1.4/src/crypt/mod.rs:16
- `hash::needs_rehash` is sync; `hash::make` and `hash::check` are async and panic without a Tokio runtime / application context; `check(plain, hash)` argument order. laravel-rust-core-0.1.4/src/hash/mod.rs:58 laravel-rust-core-0.1.4/src/hash/mod.rs:90 laravel-rust-core-0.1.4/src/hash/mod.rs:122
- Bcrypt reads only 72 bytes: `make` rejects longer input, hence the `Password` form type. laravel-rust-core-0.1.4/src/hash/mod.rs:33 docs/hashing.md:69
- Social login needs a session (`web` group); `social::user` panics without one, `social::redirect` returns a server error. Look users up by `provider` + `id`, link by `verified_email()` only. laravel-rust-0.1.4/src/auth/social/mod.rs:390 laravel-rust-0.1.4/src/auth/social/mod.rs:455 docs/social-login.md:252 docs/social-login.md:263
- `social::provider(..).with(..)` panics on reserved parameters (`client_id`, `redirect_uri`, `response_type`, `scope`, `state`, `code_challenge`, `code_challenge_method`). laravel-rust-0.1.4/src/auth/social/mod.rs:41 laravel-rust-0.1.4/src/auth/social/mod.rs:355
- Registering a driver under `google`, `github` or `microsoft` replaces the built-in one; an unconfigured provider returns `404`. docs/social-login.md:452 docs/social-login.md:450
- Email lookups are case-sensitive on PostgreSQL and SQLite: add `#[transform(lowercase)]` to the email field. docs/authentication.md:147

## Docs vs source
- Hidden (`#[doc(hidden)]` re-exports or items): `__Page`, `__PageKind`, `__VerifiedUser`, `__authenticated`, `__private`. laravel-rust-0.1.4/src/auth/mod.rs:9 laravel-rust-http-0.1.4/src/auth/pages.rs:48
- Hidden helper traits in `__private`: `DerivedAuthenticatable`, `PasswordField`, `RememberTokenField`, `DerivedMustVerifyEmail`, `EmailVerifiedField`; they appear in compiler errors. laravel-rust-http-0.1.4/src/auth/mod.rs:825 laravel-rust-http-0.1.4/src/auth/mod.rs:839 laravel-rust-http-0.1.4/src/auth/mod.rs:870 laravel-rust-http-0.1.4/src/auth/mod.rs:898 laravel-rust-http-0.1.4/src/auth/mod.rs:905
- Hidden `Encrypted` support: `__KeepCiphertext`, `__decrypt_json`, `__encrypt_json`, `__same_json`. laravel-rust-0.1.4/src/crypt/mod.rs:5 laravel-rust-database-0.1.4/src/crypt/encrypted.rs:181
- Public in the sub-crate but NOT re-exported by `laravel::auth`: `unauthenticated()` (the `401` error), `signed(encrypter, value, signature)`, `Pages`, `Provider<U>`, `Registry`, `USER_ID_KEY`, `user_id`, `AuthCache`, `RequestUser`; and `check_login` in `laravel::hash`. laravel-rust-http-0.1.4/src/auth/middleware.rs:52 laravel-rust-http-0.1.4/src/auth/mod.rs:163 laravel-rust-http-0.1.4/src/auth/mod.rs:784 laravel-rust-core-0.1.4/src/hash/mod.rs:131
- `PendingLogin` and `PendingAttempt` are re-exported but docs never name them. laravel-rust-0.1.4/src/auth/mod.rs:12
- Source-only (the docs-map does not list them): `Auth::validate`, `Auth::check_password`, `PasswordTooLong`. laravel-rust-http-0.1.4/src/auth/guard.rs:449 laravel-rust-http-0.1.4/src/auth/guard.rs:559 laravel-rust-core-0.1.4/src/hash/mod.rs:174
- Source-only: the crypt types `Cipher`, `Encrypter`, `KeyError`, `EncryptError`, `DecryptError` and the bcrypt rounds range 4..=31. laravel-rust-core-0.1.4/src/crypt/mod.rs:106 laravel-rust-core-0.1.4/src/crypt/mod.rs:188 laravel-rust-core-0.1.4/src/hash/mod.rs:13
- No `unstable`/`experimental` markers found in the scoped files.
