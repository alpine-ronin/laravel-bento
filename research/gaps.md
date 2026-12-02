# Gaps, surprises and unstable areas

Targets `laravel-rust` 0.1.4. Paths are relative to `~/.cargo/registry/src/index.crates.io-*/`.

## Release and sources

- **The 0.1.4 source is not public.** The crate was built from commit `1bd3cdf1129c`
  (`laravel-rust-0.1.4/.cargo_vcs_info.json`), which `laravel/rust-framework` does not contain on 2026-12-02; the
  latest tag is `v0.1.3` (`7837d40d8508`). The registry sources are the only reference for 0.1.4.
- **Fast release cadence.** 0.1.0 to 0.1.4 shipped between 2026-11-29 and 2026-12-01 (crates.io versions API). Sub-crates
  are pinned `=0.1.4` (`laravel-rust-0.1.4/Cargo.toml.orig:224-244`), so a project resolves one consistent set.
- **Docs ship in the crate from 0.1.4 only.** 0.1.2 excluded `/docs` (`laravel-rust-0.1.2/Cargo.toml.orig:15`);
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

## To check in later steps

- Which items are marked unstable, hidden (`#[doc(hidden)]`, `__`-prefixed re-exports such as
  `laravel::__inventory`, `laravel-rust-0.1.4/src/lib.rs:142`) or undocumented.
