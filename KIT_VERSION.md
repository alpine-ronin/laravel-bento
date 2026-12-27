# Kit version

Targets `laravel-rust` **0.7.0** (crates.io). Every code example in `skills/` is checked against this version.

Update policy: when a new `laravel-rust` release ships, the compile-test harness runs against it; the kit version
follows the framework version it was checked against.

## Changelog

### Unreleased
- `SKILL.md` says when to use the bento MCP server's tools, when they are available.

### 0.7.0
- Retargeted to `laravel-rust` 0.7.0: login attempts are throttled by default (0.6.0), so the auth checklist no longer
  tells to count them by hand.
- New traps for 0.6.0 behaviour: auth 8 (`rate_limit` calls on top of the default login throttle), ORM 11 (irregular
  and uncountable names: check the default table) and, in the migrations run-time traps, a `String` field on an
  `ip_address` column (fails on PostgreSQL only).
- Corrected: API tokens use the built-in `auth.tokens()`; `RequestGuard` is for your own credentials.
- Every trap citation re-checked in the 0.7.0 sources (286 citations, 91 moved).
- `bento-mcp` 0.7.0; `eval/base` pinned to 0.7.0, with the official skills and `AGENTS.md` of the skeleton's `v0.7.0`.

### 0.5.0
- Retargeted to `laravel-rust` 0.5.0: `one_of` takes an array (0.4.0), `queue::dispatch` returns `Option<JobId>`
  (0.5.0).
- Every trap citation re-checked in the 0.5.0 sources (288 citations, 128 moved, no claim changed).
- `bento-mcp` 0.5.0; `eval/base` pinned to 0.5.0, with the official skills, `AGENTS.md` and migrations of the
  skeleton's `v0.5.0`.

### 0.3.0
- Retargeted to `laravel-rust` 0.3.0: `Transaction` and `Connection` instead of `AnyTransaction` and `AnyConnection`,
  new migrations trap 8 (the 0.2 names) and `check_traps` rule `any-database-types`.
- New traps for 0.3.0 behaviour: errors 8 (`TokenMismatch`, no longer `419`) and routing 8 (`fallback` only answers
  `GET` and `HEAD`).
- Every trap citation re-checked in the 0.3.0 sources (lines moved, no claim changed).
- `bento-mcp` 0.3.0; `eval/base` pinned to 0.3.0, with the official skills of the skeleton's `v0.3.0`.
- Eval rerun on 0.3.0 (`eval/RESULTS.md`), and one 0.1.4 result corrected (4-job A had an invented API the harness
  missed).

### 0.2.0
- Retargeted to `laravel-rust` 0.2.0: `migrations!` taught in its module-level form, new migrations trap 7 (the 0.1
  expression form) and `check_traps` rule `migrations-expression`.
- Every trap citation re-checked in the 0.2.0 sources (lines moved, no claim changed); none of the 0.2.0 behaviour
  changes contradicts a trap.
- `bento-mcp` 0.2.0; `eval/base` pinned to 0.2.0 and used as the server's test project (`research/sandbox` stays
  the 0.1.4 record). `eval/RESULTS.md` still reports the 0.1.4 runs.

### 0.1.4
- Repository layout, eval tasks, licence.
- Compile-test harness for skill code blocks (`tests/skills-compile/`).
- `laravel-rust-traps` skill: 70 traps in 11 domains, every code block compile-checked.
- Condensed rules for `AGENTS.md`, `CLAUDE.md` and Cursor, generated from the skill.
- `bento-mcp` server: `laravel_rust_version`, `lookup_symbol`, `list_module`, `search_docs`, `check_traps`.
- Three-way eval (`eval/RESULTS.md`), README.
- `bento-mcp init` (skill and rules built into the binary), `install.sh` / `install.ps1` installers, release
  binaries for Linux, macOS and Windows on version tags, `edge` pre-release from main.
- Brand (`docs/brand/`), README for publication, `docs/INSTALL.md`, `docs/MCP-TOOLS.md`, CONTRIBUTING, SECURITY,
  issue and pull request templates.
