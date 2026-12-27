<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/docs/brand/logo-dark.svg">
    <img src="https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/docs/brand/logo.svg" alt="bento" width="380">
  </picture>
</h1>

<p align="center"><b>Keeps a coding agent's PHP Laravel habits out of your Laravel for Rust code.</b><br>
A compile-tested traps skill, condensed rules, and an MCP server that answers from the version your Cargo.lock pins.</p>

<p align="center">
  <a href="https://github.com/alpine-ronin/laravel-bento/actions/workflows/ci.yml"><img src="https://github.com/alpine-ronin/laravel-bento/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/alpine-ronin/laravel-bento/releases/latest"><img src="https://img.shields.io/github/v/release/alpine-ronin/laravel-bento?color=12161C&label=release" alt="Latest release"></a>
  <a href="https://github.com/alpine-ronin/laravel-bento/releases"><img src="https://img.shields.io/github/downloads/alpine-ronin/laravel-bento/total" alt="Release downloads"></a>
  <img src="https://img.shields.io/badge/laravel--rust-0.7.0-12161C" alt="Checked against laravel-rust 0.7.0">
  <img src="https://img.shields.io/badge/agents-Claude%20Code%20%C2%B7%20Cursor%20%C2%B7%20any%20MCP%20client-AD2E54" alt="Agents: Claude Code, Cursor, any MCP client">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-12161C" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#mcp-tools">MCP tools</a> ·
  <a href="#results">Results</a> ·
  <a href="#documentation">Docs</a>
</p>

---

[Laravel for Rust](https://github.com/laravel/rust) looks like PHP Laravel and is not. Asked for a CRUD API from
memory alone, Sonnet wrote a migration the PHP way:

```rust,compile_fail
use laravel::database::migrations::{Migration, Schema};

#[async_trait]
impl Migration for CreatePostsTable {
    async fn up(&self, schema: &Schema) -> Result<()> { /* .. */ }
}
```

None of it exists: no `Migration` trait, no `up`/`down`, no `Schema` facade, and `Result` is not in the prelude. That
task alone gave 17 compile errors (`#[derive(Model)]`, axum's `Path`, `Validator::make`, ...). Worse, in two other
tasks the migrations landed in a directory the framework never reads: it compiles, and they never run. The real code
is one function in `database/migrations/`:

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("posts", |table| { table.id(); table.string("title"); table.timestamps(); }).await
}
```

bento gives the agent the real API before it guesses: 76 traps, each with the wrong code and the fix compiled against
the release, and a server that looks names up in the exact crate version your project resolves.

## Quick start

**1. Install `bento-mcp`**, one binary with everything in it, checked against its SHA-256, in `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.sh | sh
```

On Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.ps1 | iex
```

Linux and macOS on x86_64 and aarch64, Windows on x86_64. Other systems, a given version, updating:
[docs/INSTALL.md](docs/INSTALL.md).

**2. Add the kit to your project**, from its directory:

```sh
bento-mcp init
```

**3. Connect the server** to your agent. Claude Code:

```sh
cargo fetch                          # the locked crate sources, read by the server
claude mcp add bento -- bento-mcp
```

Cursor, in `.cursor/mcp.json`:

```json
{ "mcpServers": { "bento": { "command": "bento-mcp", "args": ["--project", "${workspaceFolder}"] } } }
```

Any other MCP client: run `bento-mcp` over stdio, in the project or with `--project <dir>`.

## How it works

`bento-mcp init` writes three things into the project. Running it again gives the same files.

| File | What it is |
|---|---|
| `.claude/skills/laravel-rust-traps/` | The traps skill: 76 traps in 11 domains (migrations, ORM, requests, routing, auth, queues, testing, views, errors, CLI, bootstrap), each with the wrong code and the fix. All 107 Rust blocks compile against the release, and every wrong one really fails |
| `AGENTS.md`, `CLAUDE.md` | The top 10 traps and the canonical patterns, for projects without the official skills. Written only when absent or written by bento before: yours are never touched |
| `.cursor/rules/laravel-rust.mdc` | The same rules for Cursor, for `*.rs` and `Cargo.toml` |

The official skeleton (`laravel/rust`) ships its own `AGENTS.md` and seven skills on writing the framework. bento
complements them with what goes wrong; it replaces none of them.

The server, `bento-mcp`, is read-only and needs no network. It reads your `Cargo.lock`, then answers from that
`laravel-rust` version's sources and docs in your cargo registry, so an answer never comes from another release.

## MCP tools

| Tool | What it answers |
|---|---|
| `laravel_rust_version` | The locked `laravel-rust` and its sub-crates, with where their sources are |
| `lookup_symbol` | A type, function, macro or method: signature, doc, `laravel::` import path, file and line |
| `list_module` | What a module such as `laravel::model` exports |
| `search_docs` | The guides shipped in the crate, with links to laravel.com |
| `check_traps` | Known traps in a snippet, each with the fix and the skill file to read |

Arguments and answers: [docs/MCP-TOOLS.md](docs/MCP-TOOLS.md).

## Results

On `laravel-rust` 0.3.0: five tasks (JSON CRUD, session auth, relations, queued job, feature tests), three arms, one run per cell, Sonnet in
Claude Code with `cargo` and the crate registry readable: **A** no kit, **B** the official skills, **C** the official
skills and bento.

| Arm | Acceptance tests | Invented APIs | Silent bugs | Turns, tasks 2-5 | Cost, tasks 2-5 |
|---|---|---|---|---|---|
| A | 13/20 | 0 | 2 | 95 | $1.15 |
| B | 20/20 | 2 | 0 | 115 | $1.10 |
| C | 20/20 | 0 | 0 | 84 | $0.88 |

- **No correctness gain over the official skills**: B and C pass every test. Without any kit, two of five tasks put
  their routes under `/api` instead of the requested path, and the agent's own tests did not notice.
- **C needed the fewest turns and cost the least** on tasks 2-5, as in the previous eval on 0.1.4. One run per cell: a
  tendency, not a measured effect.
- **The MCP server was never called** in either eval, and the harness did not allow its tools: a call would have been
  denied. Its value is not measured yet.

Full table, analysis per task and raw logs: [eval/RESULTS.md](eval/RESULTS.md).

## What it does not do

- It does not compile your code: `check_traps` is a set of textual checks, with false positives, and blind to mistakes
  spread across files or at the type level. The compiler and your tests stay the judge.
- It targets one `laravel-rust` release at a time (below). On another one, `init` warns, and the server still answers
  from the version you lock, but the skill's examples may be out of date.
- It does not make the agent call the server: the agent decides. In the eval above, it never tried.

## Versions

bento is checked against `laravel-rust` **0.7.0**, and its version follows the release it was checked against. A
weekly job compiles every block of the skill against the latest release and opens an issue when one breaks. Changes:
[KIT_VERSION.md](KIT_VERSION.md).

## Documentation

| | |
|---|---|
| [INSTALL.md](docs/INSTALL.md) | The installers, a given version, from source, updating, uninstalling |
| [MCP-TOOLS.md](docs/MCP-TOOLS.md) | The five tools, their arguments and answers |
| [SKILL.md](skills/laravel-rust-traps/SKILL.md) | The traps skill: the top 10 and the domain files |
| [traps.md](research/traps.md) | The trap inventory, ranked, with the sources each fix was checked against |
| [RESULTS.md](eval/RESULTS.md) | The three-way eval: protocol, numbers, analysis, raw logs |
| [KIT_VERSION.md](KIT_VERSION.md) | Targeted version, update policy, changelog |
| [brand/](docs/brand) | Logo, icon, social preview |

## Development

```sh
git clone https://github.com/alpine-ronin/laravel-bento && cd laravel-bento
python3 tests/skills-compile/check.py               # every Rust block of the skill against laravel-rust 0.7.0
python3 scripts/gen_rules.py --check                # rules/ is up to date with the skill
cargo test --manifest-path mcp/Cargo.toml           # the server (run `cargo fetch` in eval/base first)
cargo build --release --manifest-path mcp/Cargo.toml
```

How to add a trap: [CONTRIBUTING.md](CONTRIBUTING.md). Security issues: [SECURITY.md](SECURITY.md).

## License

MIT. bento is an independent project, not affiliated with Laravel.
