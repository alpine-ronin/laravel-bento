# Gaps, surprises and unstable areas

Targets `laravel-rust` 0.1.4. Paths are relative to `~/.cargo/registry/src/index.crates.io-*/`.

## Release and sources

- **The 0.1.4 source is not public.** The crate was built from commit `1bd3cdf1129c`
  (`laravel-rust-0.1.4/.cargo_vcs_info.json`), which `laravel/rust-framework` does not contain on 2026-12-02; the
  latest tag is `v0.1.3` (`7837d40d8508`). The registry sources are the only reference for 0.1.4.
- **Fast release cadence.** 0.1.0 to 0.1.4 shipped between 2026-11-29 and 2026-12-01 (crates.io versions API). Sub-crates
  are pinned `=0.1.4` (`laravel-rust-0.1.4/Cargo.toml.orig:224-244`), so a project resolves one consistent set.
- **Docs ship in the crate from 0.1.4 only.** 0.1.2 excluded `/docs` (line 15 of `Cargo.toml.orig` in the 0.1.2 `.crate` from static.crates.io, re-read 2026-12-02;
  0.1.2 is no longer in the local registry);
  0.1.4 does not (`laravel-rust-0.1.4/Cargo.toml.orig:16`) and ships 69 files in `laravel-rust-0.1.4/docs/`. The
  official skill's `docs-path.sh` lookup therefore works from 0.1.4 on. This corrects gap #1 of the Phase 0 report,
  which was based on 0.1.2.

## Setup

- **The documented setup needs the Laravel CLI** (`curl -fsSL https://laravel.com/install.sh | sh`, then `laravel new`)
  and Node.js (`docs/installation.md:27-85`). A bare `cargo new` + `cargo add laravel-rust` setup is not documented
  as such; `docs/packages.md` is the only page that mentions `cargo new`/`cargo add`. It works:
  `research/sandbox` builds and serves with `[lib] name = "app"`, `Application::configure().with_routing(...)` and
  `main` calling `app::configure().run()` (pattern from `docs/lifecycle.md:28-33` and the `laravel/rust` skeleton).
- **Web routes return 500 without `APP_KEY`.** In the sandbox, `GET /` (web group) failed with
  `KeyError` "no application encryption key has been specified; run `cargo run -- key:generate`"
  (`laravel-rust-core-0.1.4/src/crypt/mod.rs:524`), while `/up` (health) answered 200. `key:generate` writes
  `APP_KEY` to `.env`. `laravel new` does this for you, so agents setting up a project by hand will hit it.
- The compiled binary is the console: `./target/debug/<bin> list` shows `migrate`, `make:migration`, `route:list`,
  `queue:work`, `schedule:*`, `workflow:*`, `db:seed`, `key:generate` (0.1.4, sandbox output). There is no
  `make:model`/`make:controller`; `make:migration` is the only generator.

## Docs vs source (the source wins)

Details and citations are in the "Docs vs source" section of each `research/domains/<domain>.md`.

- **Panics** (`errors.md`): docs/errors.md:325 says a panic renders a 500 page. It is a 500, but with `APP_DEBUG` the
  body is bare JSON `{"message": ..}` even to browsers, and renderers and error views are skipped
  (`laravel-rust-http-0.1.4/src/errors/mod.rs:399`).
- **Templates** (`views.md`): the docs say an undefined variable is an error; the engine runs
  `UndefinedBehavior::SemiStrict`, so `if`, `default` and `is defined` still work on undefined variables.
- **Job middleware** (`queues.md`): the docs show `fn middleware(&self) -> impl IntoMiddleware` in `#[job]`; the `Job`
  trait returns `MiddlewareGroup` and the macro converts.
- **Test env** (`testing.md`): the docs call `with_envs` entries "overrides"; `for_testing` only fills unset variables,
  while `with_envs` entries do replace.
- **Batch insert** (`orm.md`): `Many::insert` returns `Result<u64>`, the docs show `()`.
- **Commands** (`cli.md`): `with_ticks` also sets `long_running`, undocumented. `docs/structure.md` shows an `inspire`
  command that the framework does not register.

## Missing features (compared with PHP Laravel habits)

- No generators except `make:migration` (no `make:model`, `make:controller`, ...); no `migrate:rollback`,
  `migrate:refresh`, `tinker`. Migrations are forward-only (`migrations.md`).
- No named routes beyond `ResourceRoutes::name` (`routing.md`).
- No signature string for commands: clap derive attributes through `laravel::console::clap` (`cli.md`).
- No process pool or pipeline, only `task` joins (`cli.md`).
- No API to run a command from another command: `Invoke`/`Invoker` exist in `laravel-rust-console-0.1.4` but are not
  re-exported by `laravel::console` (`cli.md`).
- Vite is not configurable: the framework builds `Vite` with a fixed `build` dir and `public/hot`, and the `vite`
  crate is not re-exported (`views.md`).
- `reverb:start` is documented but `laravel-rust-reverb` (feature `reverb`) is not in the local registry, so its
  source was not checked.

## Defaults that break in production

- The default cache store is in-memory and per process: queue `max_errors`, debounce, queue pause/restart, scheduler
  overlap locks and `on_one_runner` do not hold across workers (`queues.md`).
- Jobs default to 1 try and a 60 s timeout; the timeout only cancels at an `.await` (`queues.md`).
- Job and workflow names default to the module path: moving or renaming one orphans queued or in-flight work
  (`queues.md`). `workflow:recover` must be scheduled by the app.
- Code-built `LogChannel`s ignore `LOG_*_LEVEL` (`errors.md`).

## Hidden or internal items that agents meet

`#[doc(hidden)]` or `__`-prefixed, yet they surface in compiler errors or are needed by documented code:

- Auth: `__Page`, `__PageKind`, `__VerifiedUser`, `__authenticated`, `__private`; helper traits
  `DerivedAuthenticatable`, `PasswordField`, `RememberTokenField`, `DerivedMustVerifyEmail`, `EmailVerifiedField`;
  crypt `__KeepCiphertext`, `__encrypt_json`, `__decrypt_json`, `__same_json`.
- Views: `laravel::view::data` is `#[doc(hidden)]` yet used by the docs and the prelude.
- Queues/events: `PendingDispatch::display_name`, `queue::after_commit`, `workflow::routes`, `TakesResume`,
  `__Queued`, `__AtDispatch`, `__Registration`.
- Testing: `laravel::testing::__run`, `__seed_test`. `#[laravel::test]` hardcodes `::app::testing::create`.
- Errors: `__Status`, `ResponseBoundary`, `Reporter`, `RecordReports`, `errors::{panic, report}`, `Error::at`.
- Console: `schedule:run --silent-when-idle`, `ConsoleInternals`, `trap_stop`, `process::Fakes`,
  `Application::__of_command`.
- Umbrella: `laravel::__inventory` (`laravel-rust-0.1.4/src/lib.rs:142`).

## Public in a sub-crate, not re-exported

- `laravel::auth` misses `unauthenticated()`, `signed()`, `Pages`, `Provider<U>`, `Registry`, `USER_ID_KEY`, `user_id`,
  `AuthCache`, `RequestUser`, `hash::check_login`.
- `json_value` (views), `Invoke`/`Invoker` (console), `vite::Vite`.

## Undocumented public API

- Auth: `PendingLogin`, `PendingAttempt`, `Auth::validate`, `Auth::check_password`, `PasswordTooLong`, crypt
  `Cipher`/`Encrypter`/`KeyError`/`EncryptError`/`DecryptError`, bcrypt rounds `4..=31`, `AuthConfig::discover`.
- Views: `HeadConfig::inertia_prop`; several `Head` setters (`application_name`, `color_scheme`, `og_locale`,
  `twitter_*`, `dns_prefetch`, `prefetch`, ...); `inertia::{share, try_lazy, deep_merge, preserve_fragment}`;
  `Prop::{append, prepend, append_at, prepend_at, match_on, once_as, wrapper}`;
  `Page::{with, with_header, with_headers, preserve_big_integers, without_ssr}`; `Inertia::with_errors_in`; several
  Inertia `Config` options.
- Queues: `Run::wait()`, `Run::inbox()` (auto-numbered tokens shift when a wait is inserted earlier),
  `Attempt::fail_settled`, `Batch::{has_failures, processed_jobs}`, `JobTimedOut::after`, `Ticks::validate`.
- Testing: view assertions (`assert_view_present`/`_where`/`_missing`), `assert_fragment_is`, `assert_body_failed`,
  extra status assertions, `TestCommand::sends_signal`, `RunsJobs::callback`, `TestCallback`, `RunsWorkflows`,
  `Application::listener`. The docs name no dev-dependencies.
- Errors/logging: `Error::backtrace`, `laravel::fail`, the `laravel-cloud-socket` log channel (one mention,
  docs/logging.md:89), and the "none" value of the OpenTelemetry traces exporter variable (`errors.md`).
- Console: `PromptError::{InvalidChoice, InvalidAnswer, InvalidConfiguration}`, `ProcessTimedOut::timeout`.

## Unstable markers

None found: no `unstable`/`experimental` attributes or doc markers in the 0.1.4 sources read for the eleven domain notes.

## Not covered by a domain note

Docs pages with only a docs-map section (no source-checked note): cache, broadcasting, websockets, feature-flags,
filesystem, http-client, redis, search, mail, notifications, slack, sms, time, lottery, strings, packages.
