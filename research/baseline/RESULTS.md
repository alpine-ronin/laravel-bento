# Baseline results (no kit)

Setup: each task dir is a copy of `research/sandbox` (laravel-rust =0.1.4, feature `database-sqlite`, lib `app`) plus
`TASK.md`. A fresh Sonnet subagent wrote the code from its own knowledge only: no access to `~/.cargo`, the web or
other repo dirs, no cargo runs. Its `NOTES.md` lists its guesses. Then `research/scripts/baseline_check.sh <dir>`
saved `check.log`. Caveat: rustc stops at name resolution, so these are first-pass errors; type and borrow errors
behind them are masked. Phase 7 should also measure a run where the agent may iterate with `cargo check`.

| Task | Errors | Main causes (count) |
|---|---|---|
| 1-crud | 17 | axum `Path` extractor (6); std `Result<T>` with prelude (5); `#[derive(Model)]` + `#[model(table)]` (2); `laravel::database::migrations::Migration` trait with `up`/`down` + `#[async_trait]` (3); `laravel::validation::Validator::make` (1). Also added `sqlx`, `serde` as direct deps. |
| 2-auth | 23 | `Response::json(..)` (7); `request.session()` used without `?` (6, it returns `Result<&Session>`); `request.validate(&[(field, "rules")])` + `.string()` (4); `#[derive(Model)]` (2); `User::query().where_eq().first()` (2); `Hash::check` facade (1). Auth done by hand in the session, no `Auth`/`Authenticated`. |
| 3-relation | 20 | `Response::json(..)` (4); axum `Path` (4); std `Result<T>` (4); `#[derive(Model)]` (4); `self.has_many(..)`/`self.belongs_to(..)` methods (2); `Model::find(id)` awaited as `Result<Option<_>>` (2). Migrations written as `.rs` files in `migrations/` with an `up`/`down` trait, never compiled or registered (silent: no error). No route model binding. |
| 4-job | 8 | `impl Job for ..` trait with `#[async_trait]`, `tries()`/`backoff()` methods, `handle(&self)` (2); `#[derive(Validate)]` + `#[validate(.., max = 255)]` + `FormRequest<T>` (4); `#[derive(Model)]` (2); std `Result<T>` (1). Migrations as `migrations/*.sql` (silent: never run) incl. hand-written `jobs`/`failed_jobs` tables instead of `queue::tables!()`; `log` crate instead of `tracing`; extra deps `async-trait`, `chrono`, `sqlx`. |
| 5-test | 1 | Invented `laravel::testing::TestClient` (1, in `tests/`; `cargo check --tests`). The lib compiles, with two silent bugs: routes inside the `.api(..)` file written as `/api/status` (served at `/api/api/status`), and hand-written validation with a guessed 422 body instead of `Valid<T>`. |

## Reflex frequency across the five tasks

Model via `#[derive(Model)]` 4/5; PHP-style validation (facade, rule strings, `FormRequest`, by hand) 4/5; migration as
`up`/`down` trait or `.sql` 4/4 tasks with migrations (2 never compiled); PHP-style model queries 4/5; std `Result<T>`
3/5; direct `sqlx` dep 3/5; axum `Path` 2/5; `Response::json` 2/5; `#[async_trait]` 2/5; invented trait for jobs 1/1;
hand-made auth 1/1; invented test client 1/1. Route model binding, `Authenticated<User>`, `#[job]`, `#[laravel::test]`,
`create!`/`filter`: never used.
