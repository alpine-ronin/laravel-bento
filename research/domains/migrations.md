# Migrations, schema builder, seeding (laravel-rust 0.1.4)

Docs pages: migrations.md, schema.md, seeding.md, console.md. Crates: laravel-rust-database-macros-0.1.4 (macro parsers), laravel-rust-database-0.1.4 (db/schema, db/migrations, db/seeders.rs), laravel-rust-0.1.4 (db/commands.rs, db/seed.rs, re-exports, ApplicationBuilder).

## Features
- Needs Cargo feature `database` plus one driver feature: `database-postgres`, `database-mysql`, `database-sqlite`. laravel-rust-0.1.4/Cargo.toml:53 laravel-rust-0.1.4/Cargo.toml:68 laravel-rust-0.1.4/Cargo.toml:83 laravel-rust-0.1.4/Cargo.toml:98

## File layout and naming
- Directory `database/migrations`, `.rs` files directly inside it; subdirectories and dotfiles are ignored; migrations run in file-name (sorted) order, tracked by file stem. `laravel-rust-database-macros-0.1.4/src/migrations.rs:72`
- `make:migration` writes `database/migrations/<%Y_%m_%d_%H%M%S>_<name>.rs`; name is snake-cased, only letters/digits/underscore, file created with `create_new` (fails if it exists). `laravel-rust-0.1.4/src/db/commands.rs:32` `laravel-rust-0.1.4/src/db/commands.rs:61`
- Stub is guessed from the name: `^create_(\w+)_table$` / `^create_(\w+)$` gives a `tx.schema().create(..)` stub with `table.id(); table.timestamps();`; `.+_(to|from|in)_(\w+)_table$` / `.+_(to|from|in)_(\w+)$` gives `tx.schema().alter(..)`; otherwise a blank `Ok(())` stub. `--create <TABLE>` and `--table <TABLE>` override (they conflict). `laravel-rust-0.1.4/src/db/commands.rs:92` `laravel-rust-0.1.4/src/db/commands.rs:104` `laravel-rust-0.1.4/src/db/commands.rs:36`
- Framework-table migrations in the docs are named `0001_01_01_000001_create_cache_table.rs` style (a macro invocation as the whole file). `laravel-rust-0.1.4/src/db/mod.rs:91`

## `migrations!` and registration
- `laravel::db::migrations!("<dir relative to Cargo.toml>")` — `#[proc_macro] pub fn migrations(input: TokenStream) -> TokenStream`, input is one string literal (`LitStr`) — returns `laravel::db::Migrations`; reads `CARGO_MANIFEST_DIR`, errors if the directory is missing. `laravel-rust-database-macros-0.1.4/src/lib.rs:58` `laravel-rust-database-macros-0.1.4/src/migrations.rs:11` `laravel-rust-0.1.4/src/db/mod.rs:104`
- A migration file must have a top-level `pub async fn migrate` whose single parameter is `&mut AnyTransaction<'_>` (runs in a transaction, recorded in the same transaction) or `&AnyConnection` (no transaction, recorded after `Ok`). Any other parameter is a compile error. `laravel-rust-database-macros-0.1.4/src/migrations.rs:106` `laravel-rust-database-macros-0.1.4/src/migrations.rs:140`
- Alternatively the file holds one top-level macro invocation (e.g. `laravel::cache::tables!();`); any non-`macro_rules!` item macro is accepted, and it is treated as a transaction `migrate`. `laravel-rust-database-macros-0.1.4/src/migrations.rs:97`
- A file defining `up` and/or `down` is a compile error ("migrations only run forward"); a file with neither `migrate` nor a macro is an error. `laravel-rust-database-macros-0.1.4/src/migrations.rs:114`
- If any file fails to parse with `syn`, the macro emits `Migrations::default()` (empty) plus the `mod` items, so the compiler reports the real error at the file. `laravel-rust-database-macros-0.1.4/src/migrations.rs:20`
- `laravel::foundation::ApplicationBuilder::with_migrations` — `pub fn with_migrations(self, migrations: crate::db::Migrations) -> Self` (needs `database` feature). `laravel-rust-0.1.4/src/foundation/mod.rs:749`
- `laravel::foundation::ApplicationBuilder::with_schema` — `pub fn with_schema(self, dumps: crate::db::SchemaDumps) -> Self`. `laravel-rust-0.1.4/src/foundation/mod.rs:768`
- `laravel::db::schema!("<dir>")` — `#[proc_macro] pub fn schema(input: TokenStream) -> TokenStream`, one `LitStr`; embeds `*-schema.sql` and `*-schema.dump` files, missing directory embeds none, returns `SchemaDumps`. `laravel-rust-database-macros-0.1.4/src/lib.rs:88` `laravel-rust-database-macros-0.1.4/src/schema.rs:9` `laravel-rust-0.1.4/src/db/mod.rs:124`
- `laravel::db::Migrations::add` — `pub fn add(&mut self, migrations: Self) -> &mut Self`; packages call it through `Registrar::migrations` — `pub const fn migrations(&mut self) -> &mut crate::db::Migrations`. `laravel-rust-database-0.1.4/src/db/migrations.rs:85` `laravel-rust-0.1.4/src/container/registrar.rs:437`
- Duplicate migration names across registered sets fail at startup (`Migrations::validate`, `#[doc(hidden)]`). `laravel-rust-database-0.1.4/src/db/migrations.rs:103`
- Re-exports: `laravel::db::{AnyConnection, AnyTransaction, Driver, Migrations, SchemaDumps, ...}` and the macros `migrations`, `schema`, `seeder` (macros are `pub use` in db/mod.rs; `seeder` via the big `pub use laravel_database::db::{..}` list). `laravel-rust-0.1.4/src/db/mod.rs:48`
- `build.rs` rerun hint needed to pick up added/removed files: `println!("cargo::rerun-if-changed=database/migrations");` (and `database/schema`). `docs/migrations.md:263` `docs/migrations.md:265`

## Framework table macros
All take no input (`syn::parse::Nothing`), and expand to `pub async fn migrate(tx: &mut ::laravel::db::AnyTransaction<'_>) -> ::laravel::Result<()>` (transaction migration). `laravel-rust-database-macros-0.1.4/src/tables.rs:198` `laravel-rust-database-macros-0.1.4/src/lib.rs:63`
- `laravel::cache::tables!()` (macro `cache_tables`) — creates `cache`, `cache_locks`. `laravel-rust-database-macros-0.1.4/src/lib.rs:63` `laravel-rust-database-macros-0.1.4/src/tables.rs:8` `laravel-rust-0.1.4/src/cache/mod.rs:56`
- `laravel::queue::tables!()` (macro `queue_tables`) — creates `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs`. `laravel-rust-database-macros-0.1.4/src/lib.rs:68` `laravel-rust-database-macros-0.1.4/src/tables.rs:29` `laravel-rust-0.1.4/src/queue.rs:117`
- `laravel::session::table!()` (macro `session_table`, singular) — creates `sessions`. `laravel-rust-database-macros-0.1.4/src/lib.rs:73` `laravel-rust-database-macros-0.1.4/src/tables.rs:84` `laravel-rust-0.1.4/src/session/mod.rs:54`
- `laravel::feature::table!()` (macro `feature_table`, singular) — creates `features`. `laravel-rust-database-macros-0.1.4/src/lib.rs:78` `laravel-rust-database-macros-0.1.4/src/tables.rs:100` `laravel-rust-0.1.4/src/feature/mod.rs:81`
- `laravel::workflow::tables!()` (macro `workflow_tables`) — creates `workflow_runs`, `workflow_steps`, `workflow_waits`, `workflow_resumes`, `workflow_attributes`. `laravel-rust-database-macros-0.1.4/src/lib.rs:83` `laravel-rust-database-macros-0.1.4/src/tables.rs:117` `laravel-rust-0.1.4/src/workflow.rs:75`
- There is no laravel::db path for the table macros: the user-facing names are the re-exports above. `docs/migrations.md:84`

## Schema entry points
- `laravel::db::AnyTransaction::schema` — `pub fn schema(&mut self) -> Schema<'_>`. `laravel-rust-database-0.1.4/src/db/schema.rs:80`
- `laravel::db::AnyConnection::schema` — `pub fn schema(&self) -> Schema<'_>`. `laravel-rust-database-0.1.4/src/db/schema.rs:62`
- `laravel::db::schema::Schema::create` — `pub fn create(self, table: impl Into<String>, define: impl FnOnce(&mut Blueprint)) -> Change<'a>`; qualified `"schema.table"` names allowed. `laravel-rust-database-0.1.4/src/db/schema.rs:137`
- `Schema::alter` — `pub fn alter(self, table: impl Into<String>, define: impl FnOnce(&mut Blueprint)) -> Change<'a>`. `laravel-rust-database-0.1.4/src/db/schema.rs:171`
- `Schema::drop` / `Schema::drop_if_exists` — `pub fn drop(self, table: impl Into<String>) -> Change<'a>` / `pub fn drop_if_exists(self, table: impl Into<String>) -> Change<'a>`. `laravel-rust-database-0.1.4/src/db/schema.rs:179` `laravel-rust-database-0.1.4/src/db/schema.rs:188`
- `Schema::rename` — `pub fn rename(self, from: impl Into<String>, to: impl Into<String>) -> Change<'a>` (does not rename indexes/FKs). `laravel-rust-database-0.1.4/src/db/schema.rs:199`
- `Schema::ensure_vector_extension` — `pub fn ensure_vector_extension(self) -> Change<'a>`. `laravel-rust-database-0.1.4/src/db/schema.rs:289`
- `Schema::without_foreign_key_constraints` — `pub async fn without_foreign_key_constraints<T>(self, callback: impl AsyncFnOnce(&mut AnyTransaction<'_>) -> Result<T>) -> Result<T>`; fails when called on a transaction's schema, use `db::default_connection()?.schema()`. `laravel-rust-database-0.1.4/src/db/schema.rs:242`
- `laravel::db::schema::Change` — `impl<'a> IntoFuture for Change<'a>`: nothing runs until `.await`; `pub fn to_sql(&self) -> Result<Vec<String>>` returns SQL instead. `laravel-rust-database-0.1.4/src/db/schema.rs:310` `laravel-rust-database-0.1.4/src/db/schema.rs:358` `laravel-rust-database-0.1.4/src/db/schema.rs:373`
- Inspection (each returns `BoxFuture<'a, Result<..>>`, same `Schema`): `pub fn has_table(self, table: impl Into<String>) -> BoxFuture<'a, Result<bool>>`, `pub fn has_column(self, table: impl Into<String>, column: impl Into<String>) -> BoxFuture<'a, Result<bool>>`, `pub fn has_columns(self, table: impl Into<String>, columns: impl IntoColumns) -> BoxFuture<'a, Result<bool>>`, `pub fn has_index(self, table: impl Into<String>, index: impl IntoIndexName) -> BoxFuture<'a, Result<bool>>`, `has_unique` (same shape), `has_view`, `tables()`, `views()`, `types()`, `columns(table)`, `indexes(table)`, `foreign_keys(table)`. `laravel-rust-database-0.1.4/src/db/schema/inspect.rs:142` `laravel-rust-database-0.1.4/src/db/schema/inspect.rs:179` `laravel-rust-database-0.1.4/src/db/schema/inspect.rs:237` `laravel-rust-database-0.1.4/src/db/schema/inspect.rs:198` `laravel-rust-database-0.1.4/src/db/schema/inspect.rs:431`
- Public path of builder types: `laravel::db::schema::{Blueprint, ColumnDefinition, DropColumns, ForeignColumns, ForeignKeyDefinition, IndexDefinition, IntoColumns, IntoIndexName, Lock, ReferentialAction, Timestamps, Column, ForeignKey, Index, Table, TypeKind, UserType, View}` (module `laravel::db::schema` is re-exported by name; `Schema`, `Change` are `pub struct` in it). `laravel-rust-database-0.1.4/src/db/schema.rs:42` `laravel-rust-database-0.1.4/src/db/schema.rs:91` `laravel-rust-0.1.4/src/db/mod.rs:56`

## Blueprint: table options and column types
All column methods are `&mut self`, take `name: impl Into<String>` and return `&mut ColumnDefinition` unless noted. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:67`
- `Blueprint::temporary` — `pub const fn temporary(&mut self)`; also `pub fn engine(&mut self, engine: impl Into<String>)`, `charset`, `collation`, `comment` (same shape). `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:530` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:535` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:540` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:545` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:550`
- `id` — `pub fn id(&mut self) -> &mut ColumnDefinition` (no name; unsigned big int auto-increment primary key). `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:109`
- `increments`, `big_increments`, `medium_increments`, `small_increments`, `tiny_increments`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:114` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:119` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:124` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:129` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:134`
- `integer`, `big_integer`, `medium_integer`, `small_integer`, `tiny_integer`, `float`, `double`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:139` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:144` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:150` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:155` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:161` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:169` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:174`
- `decimal` — `pub fn decimal(&mut self, name: impl Into<String>, total: u8, places: u8) -> &mut ColumnDefinition`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:180`
- `boolean`, `char`, `string`, `tiny_text`, `text`, `medium_text`, `long_text`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:185` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:191` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:197` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:203` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:209` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:215` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:221`
- `enumeration` / `set` — `pub fn enumeration(&mut self, name: impl Into<String>, values: impl IntoColumns) -> &mut ColumnDefinition` (the Rust name is `enumeration`, not `enum`). `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:227` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:233`
- `json`, `jsonb`, `date`, `date_time`, `time`, `time_tz`, `timestamp`, `year`, `binary`, `uuid`, `ulid`, `ip_address`, `mac_address`, `geometry`, `geography`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:238` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:244` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:249` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:260` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:270` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:282` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:298` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:338` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:348` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:360` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:365` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:387` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:392` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:397` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:403`
- `timestamps` — `pub fn timestamps(&mut self) -> Timestamps<'_>` (nullable `created_at`/`updated_at`; `Timestamps::precision(&mut self, precision: u8) -> &mut Self`, not a `ColumnDefinition`). `soft_deletes` — `pub fn soft_deletes(&mut self) -> &mut ColumnDefinition` (nullable `deleted_at`). `remember_token` (nullable, length 100). `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:318` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:712` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:333` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:453`
- `foreign_id`, `foreign_uuid`, `foreign_ulid`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:371` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:376` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:381`
- `vector` — `pub fn vector(&mut self, name: impl Into<String>, dimensions: u32) -> &mut ColumnDefinition`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:411`
- Morphs return nothing, take `&str`: `pub fn morphs(&mut self, name: &str)`, `nullable_morphs`, `uuid_morphs`, `nullable_uuid_morphs`, `ulid_morphs`, `nullable_ulid_morphs`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:417` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:422` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:427` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:442`

## ColumnDefinition modifiers
All `&mut self -> &mut Self`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:761`
- `nullable` (`pub const fn nullable(&mut self) -> &mut Self`), `default` (`pub fn default(&mut self, value: impl IntoExpr) -> &mut Self`, accepts literals or `db::raw!`), `use_current`, `use_current_on_update`, `stored_as(expr: impl IntoExpr)`, `virtual_as(expr: impl IntoExpr)`, `unsigned`, `auto_increment`, `starting_value(value: u64)`, `length(length: u32)`, `fixed`, `precision(digits: u8)`, `comment`, `charset`, `collation`, `after(column)`, `first`, `invisible`, `instant`, `lock(lock: Lock)`, `primary`, `unique`, `index`, `full_text`, `spatial_index`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:797` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:819` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:825` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:834` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:844` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:851` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:858` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:867` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:876` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:882` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:901` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:911` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:923` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:941` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:947` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:965` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:972` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:978` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:984` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:990` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:996` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1006` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1012`
- `Blueprint::after` — `pub fn after(&mut self, column: impl Into<String>, columns: impl FnOnce(&mut Self))` (add several columns after one). `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:611`
- `lock` takes `laravel::db::schema::Lock` — `pub enum Lock` variants `None`, `Shared`, `Exclusive`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1372`

## Alter, rename, drop
- `change` — `pub const fn change(&mut self) -> &mut Self` on a column: modifies an existing column and replaces its whole definition (omitted modifiers are removed). `using` — `pub fn using(&mut self, expr: impl IntoExpr) -> &mut Self` (PostgreSQL cast, e.g. `db::raw!("birthday::date")`). `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1029` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1036`
- `drop_column` — `pub fn drop_column(&mut self, columns: impl IntoColumns) -> &mut DropColumns` (`&str`, `String`, arrays, `Vec`, slices); `DropColumns::instant`. `rename_column` — `pub fn rename_column(&mut self, from: impl Into<String>, to: impl Into<String>)`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:555` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1354` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:568` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1569`
- `drop_timestamps`, `drop_soft_deletes`, `drop_remember_token` (no args), `drop_morphs(&mut self, name: &str)`, `drop_constrained_foreign_id(&mut self, column: impl Into<String>) -> &mut DropColumns`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:576` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:581` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:586` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:591` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:675`
- Index drops take `impl IntoIndexName` (index name `&str`/`String`, or a column list `[..]`/`Vec`/slice): `pub fn drop_unique(&mut self, index: impl IntoIndexName)`, `drop_index`, `drop_full_text`, `drop_spatial_index`, `drop_vector_index`, `drop_foreign`; `pub fn drop_primary(&mut self)` (no arg); `pub fn rename_index(&mut self, from: impl Into<String>, to: impl Into<String>)`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:633` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:639` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:644` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:649` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:654` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:660` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:622` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:687` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1623`
- `check` — `pub fn check(&mut self, name: impl Into<String>, condition: impl Into<Condition>)` (`db::col("votes").ge(0)`); `pub fn drop_check(&mut self, name: impl Into<String>)`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:521` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:682`

## Indexes
- Table-level, all `columns: impl IntoColumns` returning `&mut IndexDefinition`: `pub fn primary(&mut self, columns: impl IntoColumns) -> &mut IndexDefinition`, `unique`, `index`, `full_text`, `spatial_index`; `pub fn vector_index(&mut self, column: impl Into<String>) -> &mut IndexDefinition`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:466` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:472` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:477` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:484` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:489` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:495`
- `IndexDefinition`: `pub fn name(&mut self, name: impl Into<String>) -> &mut Self`, `language(&mut self, language: impl Into<String>)`, `algorithm(&mut self, algorithm: impl Into<String>)`, `pub const fn online(&mut self) -> &mut Self` (PostgreSQL concurrent index build), `pub const fn lock(&mut self, lock: Lock) -> &mut Self`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1231` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1240` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1256` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1275` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1292`

## Foreign keys
- `ColumnDefinition::constrained` — `pub fn constrained(&mut self) -> &mut ForeignKeyDefinition`; table is the column name minus `_id`, pluralised (`user_id` -> `users`). `references` — `pub fn references(&mut self, table: impl Into<String>) -> &mut ForeignKeyDefinition`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1043` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1058`
- `Blueprint::foreign` — `pub fn foreign(&mut self, columns: impl IntoColumns) -> ForeignColumns<'_>`; then `ForeignColumns::references` — `pub fn references(self, table: impl Into<String>, columns: impl IntoColumns) -> &'b mut ForeignKeyDefinition`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:512` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1309`
- `ForeignKeyDefinition` (all `&mut self -> &mut Self`, `const fn` except `name`/`column`): `name(impl Into<String>)`, `column(impl Into<String>)` (referenced column other than `id`), `on_delete(action: ReferentialAction)`, `on_update`, `cascade_on_delete`, `restrict_on_delete`, `null_on_delete`, `no_action_on_delete`, `cascade_on_update`, `restrict_on_update`, `null_on_update`, `no_action_on_update`, `deferrable`, `initially_deferred`, `lock(lock: Lock)`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1456` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1470` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1478` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1484` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1490` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1495` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1500` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1505` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1510` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1515` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1520` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1533` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1549` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1556`
- `pub enum ReferentialAction` — `Cascade`, `Restrict`, `SetNull`, `SetDefault`, `NoAction`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1402`

## Console commands
Registered by db/commands.rs (Make, Migrate, Fresh, Status, Dump) and db/seed.rs (Seed). laravel-rust-0.1.4/src/db/commands.rs:21 laravel-rust-0.1.4/src/db/seed.rs:15 laravel-rust-0.1.4/src/db/mod.rs:126 laravel-rust-0.1.4/src/db/mod.rs:127
- `make:migration <name> [--create <TABLE> | --table <TABLE>]`. `laravel-rust-0.1.4/src/db/commands.rs:33`
- `migrate [--database <CONNECTION>] [--force] [--schema-path <PATH>] [--schema-only] [--seed] [--seeder <name>]`. `laravel-rust-0.1.4/src/db/commands.rs:138` `laravel-rust-0.1.4/src/db/commands.rs:186`
- `migrate:fresh` — same options as `migrate` (flattened `MigrateOptions`); drops all tables of the connection (`drop_all`) then migrates. `laravel-rust-0.1.4/src/db/commands.rs:162` `laravel-rust-0.1.4/src/db/commands.rs:215`
- `migrate:status [--database <CONNECTION>]`; statuses `ran`, `pending`, `pending, out of order`, `ran, not registered`. `laravel-rust-0.1.4/src/db/commands.rs:279` `laravel-rust-0.1.4/src/db/commands.rs:301`
- `schema:dump [--database <CONNECTION>] [--path <PATH>] [--prune] [--without-migration-data]`. `laravel-rust-0.1.4/src/db/commands.rs:369`
- `db:seed [seeder] [--database <CONNECTION>] [--force]` (positional seeder name). `laravel-rust-0.1.4/src/db/seed.rs:23`
- `--force` skips the production prompt (`confirmed`): prompt is only shown when `config().app.env.is_production()`; answering no returns exit code 1. `laravel-rust-0.1.4/src/db/commands.rs:533`
- Commands list in the sandbox binary (`cargo run -- list`): `make:migration`, `migrate`, `migrate:fresh`, `migrate:status`, `schema:dump`, `db:seed`. No `migrate:rollback`, `migrate:reset`, `migrate:refresh`, `migrate:install` exists.

## Seeding
- `laravel::db::seeder` — attribute macro `#[proc_macro_attribute] pub fn seeder(args: TokenStream, input: TokenStream) -> TokenStream`; args `Punctuated<Ident, Token![,]>` of exactly `default` and `without_events`, each at most once, otherwise error. `laravel-rust-database-macros-0.1.4/src/lib.rs:93` `laravel-rust-database-macros-0.1.4/src/seeder.rs:16` `laravel-rust-database-0.1.4/src/db.rs:372`
- Function constraints (compile errors): `async`, no generics, no parameters, return type's last path segment is `Result<()>` (one generic arg, unit), e.g. `laravel::Result<()>`; `Result<u64>` or `Result<(), MyError>` rejected. `laravel-rust-database-macros-0.1.4/src/seeder.rs:40` `laravel-rust-database-macros-0.1.4/src/seeder.rs:99`
- Generated: the original function (same name/visibility) wrapped in `::laravel::db::__seed(name, body).await` (runs once per run), plus `inventory::submit!` of a `__Seeder { crate_name, name, path, default, run }`; `without_events` wraps the body in `::laravel::model::without_events`. `laravel-rust-database-macros-0.1.4/src/seeder.rs:58` `laravel-rust-database-0.1.4/src/db/seeders.rs:22`
- CLI name is the function name with raw-identifier prefix stripped (`name.unraw()`). `laravel-rust-database-macros-0.1.4/src/seeder.rs:57`
- Discovery: only the crate named `app` is discovered automatically (`registrar.seeders.discover("app")`); another crate's seeders need `ApplicationBuilder::with_seeders` — `pub fn with_seeders(self, configure: impl FnOnce(&mut crate::db::Seeders, &Config) + 'static) -> Self` with `seeders.discover(env!("CARGO_CRATE_NAME"))`. `laravel-rust-0.1.4/src/foundation/mod.rs:1044` `laravel-rust-0.1.4/src/foundation/mod.rs:706` `laravel-rust-database-0.1.4/src/db.rs:366`
- Startup fails when two discovered seeders share a name or two are `default`. `laravel-rust-database-0.1.4/src/db.rs:371` `laravel-rust-database-0.1.4/src/db/seeders.rs:81`
- `db:seed` with no name runs the one `#[seeder(default)]`; errors "there's no default seeder" / "there are no seeders" / "seeder `x` isn't defined". `Seeders::find` is `#[doc(hidden)]`. `laravel-rust-database-0.1.4/src/db/seeders.rs:102`
- Test helpers: `ApplicationBuilder::refresh_database`, `seed`, `seed_once`. `laravel-rust-0.1.4/src/foundation/mod.rs:827` `laravel-rust-0.1.4/src/foundation/mod.rs:854` `laravel-rust-0.1.4/src/foundation/mod.rs:897`
- `docs/seeding.md:21` `docs/seeding.md:54` `docs/seeding.md:144` `docs/seeding.md:175`

## Canonical example (`schema.md`)
Migration (verbatim, docs/schema.md:34):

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

Framework table migration (verbatim, `laravel-rust-0.1.4/src/db/mod.rs:91` doc comment): file `database/migrations/0001_01_01_000001_create_cache_table.rs` containing only `laravel::cache::tables!();`.

## Canonical example: seeder (`seeding.md`)
Seeder (verbatim, docs/seeding.md:31):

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

## Traps
- No up/down, no Schema facade, no rollback: the function is `migrate`; defining `up` or `down` is a compile error, and no rollback, reset or refresh command exists. `laravel-rust-database-macros-0.1.4/src/migrations.rs:114`
- `migrate` must take exactly one parameter typed `&mut AnyTransaction<'_>` or `&AnyConnection`, matched by the last path segment; no `&mut Transaction`, no `&AnyConnection` plus others. `laravel-rust-database-macros-0.1.4/src/migrations.rs:140`
- Schema calls are lazy: `tx.schema().create(..)` returns `Change`, nothing runs without `.await`; each statement needs its own `tx.schema()`; `?` is needed per statement if not the tail expression. `laravel-rust-database-0.1.4/src/db/schema.rs:373`
- Adding or deleting a migration file does not recompile without a `build.rs` with `cargo::rerun-if-changed=database/migrations`; editing an existing file does. Same for `database/schema`. `laravel-rust-0.1.4/src/db/mod.rs:100`
- Non-transactional (`&AnyConnection`) migrations are recorded only after `Ok`; a mid-way failure leaves earlier statements committed, so write them idempotently. MySQL/MariaDB DDL commits implicitly even in transactional migrations. `laravel-rust-0.1.4/src/db/mod.rs:79`
- Fluent order matters: `.nullable()` / other column modifiers go before `.constrained()` / `.references(..)`, which return `&mut ForeignKeyDefinition` (no `nullable`). `.constrained()` guesses the table by pluralising the column name; use `.references("table")` when it is irregular. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1043`
- `timestamps()` returns `Timestamps`, not `ColumnDefinition`: it only supports `.precision(..)`, and the columns are nullable. The enum column is `enumeration(name, values)`. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:318` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:227`
- `.change()` redefines the full column; any modifier left out (nullable, default) is dropped. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1029`
- `without_foreign_key_constraints` only works on a connection's schema (`db::default_connection()?.schema()`), not `tx.schema()`. `laravel-rust-database-0.1.4/src/db/schema.rs:242`
- Table macros are `cache::tables!`, `queue::tables!`, `workflow::tables!` (plural) but `session::table!`, `feature::table!` (singular); they accept no arguments and the file may hold only that invocation (no extra `migrate`). `laravel-rust-database-macros-0.1.4/src/lib.rs:63` `laravel-rust-0.1.4/src/session/mod.rs:54` `laravel-rust-0.1.4/src/feature/mod.rs:81`
- `#[seeder]` functions take no parameters and must return exactly `laravel::Result<()>`; use `laravel::resolve` for services. Seeders outside the `app` crate are not discovered unless `with_seeders`. `laravel-rust-database-macros-0.1.4/src/seeder.rs:46` `laravel-rust-0.1.4/src/foundation/mod.rs:1044`
- `--seed`/`--seeder` on `migrate` look up the seeder before connecting; `--seeder <name>` alone (without `--seed`) still seeds. `migrate:fresh` drops every table on the connection, including non-framework ones. `laravel-rust-0.1.4/src/db/commands.rs:269` `laravel-rust-0.1.4/src/db/commands.rs:215`
- On a server run `./app migrate --force`: the `laravel` CLI is not installed there, and in production without `--force` the command prompts. `laravel-rust-0.1.4/src/db/commands.rs:533`

## Docs vs source
- Docs list `.lock(Lock::None)` etc. but the source also has `Lock::Exclusive`, `ColumnDefinition::fixed`, `ForeignKeyDefinition::initially_deferred`, `ForeignKeyDefinition::on_delete/on_update(ReferentialAction)` and `ReferentialAction::{SetDefault}`: not in the docs-map summary. `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1372` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:901` `laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:1402`
- `__Seeder`, `__Migration`, `__Step` and `Seeders` are `#[doc(hidden)]` re-exports hidden too: `Migrations::__new` laravel-rust-database-0.1.4/src/db/migrations.rs:94 `Migrations::validate` laravel-rust-database-0.1.4/src/db/migrations.rs:103 `Seeders::find` laravel-rust-database-0.1.4/src/db/seeders.rs:102. `laravel-rust-0.1.4/src/db/mod.rs:41`
- `make:migration` stub guessing (the create_ and to/from/in name patterns) is in the source, not described in the docs-map. `laravel-rust-0.1.4/src/db/commands.rs:92`
- Otherwise docs and source agree on the checked signatures.
