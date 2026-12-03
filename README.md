# bento: a Laravel Rust agent kit

Tools that help coding agents write correct [Laravel for Rust](https://github.com/laravel/rust) code: a
compile-tested traps skill, condensed rules for projects that do not start from the official skeleton, and an MCP
server for version-accurate symbol lookups.

The official skeleton (`laravel/rust`) already ships `AGENTS.md` and seven skills under `.agents/skills/`. This kit
complements them; it does not replace them.

## The problem

Laravel for Rust looks like PHP Laravel and is not. Asked to write a CRUD API from memory alone (no crate source, no
`cargo`), Sonnet wrote a migration the PHP way:

```rust,compile_fail
use laravel::database::migrations::{Migration, Schema};

#[async_trait]
impl Migration for CreatePostsTable {
    async fn up(&self, schema: &Schema) -> Result<()> { /* .. */ }
}
```

None of it exists: no `Migration` trait, no `up`/`down`, no `Schema` facade, and `Result` is not in the prelude. That
task alone gave 17 compile errors (`#[derive(Model)]`, axum's `Path`, `Validator::make`, ...), and in two other tasks
migrations landed in a directory the framework never reads, which compiles and silently never runs. The real code is
one function in `database/migrations/`:

```rust
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("posts", |table| { table.id(); table.string("title"); table.timestamps(); }).await
}
```

Sources: `research/baseline/` (five no-kit runs) and the ranked inventory in `research/traps.md`. When the same model
can read the crate and run `cargo`, it recovers on its own; see [Results](#results).

## 30-second install

The whole kit is one binary, `bento-mcp`: the MCP server, with the skill and rules built in. Install it (Linux and
macOS, x86_64 and aarch64; checked against its SHA-256, in `~/.local/bin`, no `sudo`):

```sh
curl -fsSL https://raw.githubusercontent.com/alpine-ronin/bento/main/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/alpine-ronin/bento/main/install.ps1 | iex
```

Then, in your project:

```sh
bento-mcp init
```

`init` writes the traps skill to `.claude/skills/laravel-rust-traps/`, the rules to `AGENTS.md` and `CLAUDE.md` (only
when absent or written by bento before; your own files are never overwritten) and `.cursor/rules/laravel-rust.mdc`,
then prints the MCP setup commands for Claude Code and Cursor. Rerunning it gives the same files.

A given release: `sh -s -- 0.1.4` (or `$env:BENTO_VERSION = "0.1.4"` on Windows); the main branch: `sh -s -- dev-main`.
`BENTO_INSTALL_DIR` installs elsewhere. Rerun the installer to update, then `bento-mcp init` in each project.

## What is in the kit

- `skills/laravel-rust-traps/`: 70 traps in 11 domains (migrations, ORM, requests, routing, auth, queues, testing,
  views, errors, CLI, bootstrap), each as wrong code and the verified fix. All 106 Rust blocks are compiled against
  `laravel-rust` 0.1.4; the wrong side is `compile_fail` and must really fail.
- `rules/`: the top 10 traps and canonical patterns in one file, generated from the skill
  (`scripts/gen_rules.py`), for `AGENTS.md`, `CLAUDE.md` and Cursor. Meant for projects without the official skills.
- `mcp/`: `bento-mcp`, a read-only stdio MCP server answering from the version locked in your `Cargo.lock` (below),
  and `bento-mcp init`, which writes the skill and rules above (compiled into the binary) into a project.
- `tests/skills-compile/`: the compile harness. `eval/`: the three-way eval, tasks, harness and raw logs.

## MCP server

`bento-mcp` is a read-only stdio server that answers from the `laravel-rust` version locked in your project's
`Cargo.lock`, using the sources and docs already in your cargo registry (`$CARGO_HOME`, default `~/.cargo`). It needs
no network. Tools:

- `laravel_rust_version`: the locked `laravel-rust` and its sub-crates.
- `lookup_symbol`: a type, function, macro or method with its signature, doc and `laravel::*` path.
- `list_module`: what a module such as `laravel::model` exports.
- `search_docs`: the crate's `docs/`, with links to laravel.com.
- `check_traps`: warns about known traps in a snippet.

Install it as above, or build it (Rust 1.88 or newer), which gives a single 7.5 MB binary:

```sh
cargo build --release --manifest-path mcp/Cargo.toml
# binary: mcp/target/release/bento-mcp
```

The project is the server's working directory, or the directory given with `--project <dir>`. Run `cargo fetch` in
the project once so the locked sources are in the registry.

### Claude Code

From your project directory:

```sh
claude mcp add bento -- bento-mcp
```

### Cursor

In `.cursor/mcp.json` at the project root:

```json
{
  "mcpServers": {
    "bento": {
      "command": "bento-mcp",
      "args": ["--project", "${workspaceFolder}"]
    }
  }
}
```

## Results

Five tasks (JSON CRUD, session auth, relations, queued job, feature tests), three arms, one run per cell, Sonnet in
Claude Code with `cargo` and the crate registry readable: **A** no kit, **B** official skills, **C** official skills +
this kit. Full table and analysis: [eval/RESULTS.md](eval/RESULTS.md).

| Arm | Acceptance tests | Invented APIs | Silent bugs | Turns, tasks 2-5 | Cost, tasks 2-5 |
|---|---|---|---|---|---|
| A | 20/20 | 0 | 0 | 187 | $1.95 |
| B | 20/20 | 0 | 0 | 175 | $1.78 |
| C | 20/20 | 0 | 0 | 117 | $1.49 |

What this shows, and what it does not:

- **No measured correctness gain.** Every run in every arm passed every test: the tasks hit a ceiling. Given the
  source and a compiler, the model fixes its PHP reflexes by itself.
- **C needed about a third fewer turns** on tasks 2-5. One run per cell, so a tendency, not a measured effect; on
  task 1, C was the most expensive run.
- **The MCP server was never called**, so its value is untested by this eval.
- Not yet measured: tasks aimed at the silent traps (unregistered migrations, futures never awaited, lazy relations),
  where the compiler does not help.

## Targeted version

`laravel-rust` 0.1.4. When a new release ships, the compile harness runs against it (weekly CI job, with
`LARAVEL_RUST_VERSION='*'`); the kit version follows the framework version it was checked against. See
[KIT_VERSION.md](KIT_VERSION.md).

## Contributing: adding a trap

1. Find the trap in a real run (a compile error the message does not fix, or code that compiles and misbehaves), and
   confirm the right API in the crate source under `~/.cargo/registry/src/*/laravel-rust-0.1.4/`.
2. Add it to the domain file in `skills/laravel-rust-traps/`: a `### N. ` heading, the wrong code in a
   `` ```rust,compile_fail,E0xxx `` block (or a plain block plus an explanation when it compiles but is wrong), the
   fix in a `` ```rust `` block (`` ```rust,fragment `` for statements).
3. `python3 tests/skills-compile/check.py skills/laravel-rust-traps/<domain>.md` must pass.
4. If it belongs in the top 10, edit the table in `SKILL.md`, then `python3 scripts/gen_rules.py` and
   `python3 tests/skills-compile/check.py rules`.
5. If it can be spotted in a snippet, add a check to `mcp/src/traps.rs` and its expected block to
   `mcp/tests/traps.rs` (a test fails for any untested check), then `cargo test --manifest-path mcp/Cargo.toml`.

CI runs all of the above on each push.

## License

MIT, see [LICENSE](LICENSE).
