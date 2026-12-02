# Mission brief

The user's original brief (2026-12-01), kept verbatim as the spec. Decisions taken since are in `PLAN.md`: the Phase 0
outcome is **pivot**, which narrows Phases 3, 4 and 7 (see the top of `PLAN.md`). The repo is `alpine-ronin/bento`
(this directory), not a new `laravel-rust-agent-kit/` folder.

---

# Mission: build `laravel-rust-agent-kit`

You are working on my laptop on a new open source project for my GitHub org `alpine-ronin`.

## Context

- Taylor Otwell released **Laravel for Rust** (`laravel-rust` crate on crates.io, v0.1.x, published late November 2026). It is an umbrella over ~26 crates built on Axum, Tokio and SQLx. Docs: https://laravel.com/rust/docs/installation
- The framework is days old. AI coding agents (Claude Code, Codex, Cursor) know almost nothing about it, so they hallucinate APIs, usually by writing PHP-Laravel-style code (facades, magic methods, Eloquent-style dynamic properties) that does not compile in Rust.
- Goal: ship an **agent kit** that makes coding agents write correct Laravel Rust code: skills + rules files + an MCP server that serves version-accurate docs and API signatures.
- I am a senior PHP/Symfony engineer. I already maintain similar projects (php-agent-config, Airlock, Kekkai). Do not explain basics to me.

## Absolute rules

1. **Zero invented APIs.** Every type, function, macro, trait, method, feature flag or CLI command you write in skills or docs must be verified against the actual crate source (in `~/.cargo/registry/src/`) or the official docs. Every claim in your research notes must cite `crate/path/file.rs:line` or a docs URL.
2. **Every code example must compile.** Code blocks in skills are tested in CI against the pinned `laravel-rust` version (see Phase 5). If you cannot make an example compile, remove it, do not "approximate".
3. **Pin the version.** Record the exact `laravel-rust` version the kit targets in `KIT_VERSION.md` and in every skill's frontmatter or header.
4. **Stop points.** Stop and wait for my review at the end of Phase 0, Phase 2 and Phase 4. Give me a short summary each time.
5. Small commits with clear messages. **Never push** to a remote without my explicit approval.
6. Write everything (docs, skills, README, code comments) in English.
7. If something blocks you (network, missing docs, ambiguous API), say so explicitly. Do not work around it silently.

---

## Phase 0: Check for overlap (STOP after)

Before building anything:

1. Check whether Laravel already provides AI agent guidance for Laravel Rust: Laravel Boost, an official MCP server, `AGENTS.md`/`CLAUDE.md` files in the official repos, or a docs page about AI.
2. Search GitHub and crates.io for existing community projects: "laravel-rust" + "skills", "mcp", "agents", "cursor rules", "claude".
3. Give me a short report: what exists, what it covers, what gap is left. Recommend **go / pivot / stop**. Wait for my decision.

## Phase 1: Research the framework

1. Create a scratch project in `./research/sandbox` with `cargo new` and add `laravel-rust` at the latest version, following the official installation docs. Get a minimal app compiling and running.
2. Locate the crate sources in `~/.cargo/registry/src/`. List all ~26 sub-crates, with their role and their main public modules.
3. Read the official docs end to end. Save a structured summary in `research/docs-map.md` (one section per docs page, with key APIs and links).
4. For each domain below, write `research/<domain>.md` with: the public API surface (exact signatures), the canonical usage pattern, feature flags, and source/docs citations.
   - Application bootstrap and config/env
   - Routing, controllers, middleware
   - Requests, validation, responses
   - ORM / models / relationships / query builder
   - Migrations and seeding
   - Auth (sessions, guards, password hashing)
   - Views (MiniJinja) and Inertia
   - Queues, jobs, scheduling, workflows (if present)
   - Testing utilities
   - Error handling and logging
   - CLI / artisan equivalent (if present)
5. Note anything that is missing, undocumented or marked unstable in `research/gaps.md`.

## Phase 2: Agent trap inventory (STOP after)

This is the core value of the kit. Build `research/traps.md`: a table of the mistakes an agent will most likely make.

| Domain | What an agent will write (PHP-Laravel habit) | Why it fails in Laravel Rust | Correct code (verified) | Source |

Method:
1. Using your own knowledge of PHP Laravel, list the reflexes that do not carry over: facades, global helpers, `$model->dynamic_property`, `Model::where()` static magic, untyped arrays as DTOs, `request()->input()`, implicit route model binding, `dd()`, config arrays, service container autowiring, etc.
2. For each one, find the real Laravel Rust equivalent in the source, or mark it "no equivalent".
3. Also list Rust-specific traps for this framework: async/await placement, `Send`/`'static` bounds in handlers, extractor ordering (Axum), SQLx compile-time checks and `DATABASE_URL`, needed feature flags (e.g. `database-sqlite`), error type conversions with `?`.
4. **Empirical test:** in `research/baseline/`, give a fresh agent session with no kit 5 realistic tasks (CRUD resource with validation, auth-protected route, migration + relation, queued job, feature test). Record the code it produces and the `cargo check` errors. These failures feed the trap list and become the "before" of the demo.

Stop here and show me the top 20 traps ranked by frequency × severity.

## Phase 3: Repository structure

Create the repo `laravel-rust-agent-kit/`:

```
laravel-rust-agent-kit/
├── README.md
├── KIT_VERSION.md                # targeted laravel-rust version + changelog
├── LICENSE                       # MIT
├── skills/                       # Claude Code skills format
│   ├── laravel-rust-core/SKILL.md          # always-on: mental model, top traps, conventions
│   ├── laravel-rust-routing/SKILL.md
│   ├── laravel-rust-validation/SKILL.md
│   ├── laravel-rust-orm/SKILL.md
│   ├── laravel-rust-migrations/SKILL.md
│   ├── laravel-rust-auth/SKILL.md
│   ├── laravel-rust-views-inertia/SKILL.md
│   ├── laravel-rust-queues/SKILL.md
│   ├── laravel-rust-testing/SKILL.md
│   └── laravel-rust-errors/SKILL.md
├── rules/                        # same knowledge, condensed, for other agents
│   ├── AGENTS.md
│   ├── CLAUDE.md
│   └── cursor/laravel-rust.mdc
├── mcp/                          # MCP server, written in Rust
│   ├── Cargo.toml
│   └── src/
├── tests/
│   └── skills-compile/           # harness that compiles every skill code block
├── eval/                         # before/after benchmark
│   ├── tasks/
│   └── run.sh
└── scripts/
    └── install.sh                # copies skills/rules into a target project
```

Adjust the skill list to what Phase 1 actually found (drop a domain if the framework does not have it, add one if needed).

## Phase 4: Write the skills and rules (STOP after)

Each `SKILL.md`:

- YAML frontmatter: `name`, `description` (one sentence, written so the agent loads it at the right moment: name the concrete triggers, e.g. "Use when defining models, relationships or queries with Laravel for Rust").
- Header line: `Targets laravel-rust X.Y.Z`.
- Sections, in this order:
  1. **Mental model**: 3 to 5 lines, how it differs from PHP Laravel.
  2. **Canonical patterns**: the complete, compilable code for the most common tasks in this domain (with `use` statements and required feature flags).
  3. **Do not write**: the traps from Phase 2 for this domain, as "wrong → right" pairs.
  4. **Checklist** before finishing a task in this domain (e.g. "ran `cargo check`", "added the feature flag").
  5. **Sources**: docs URLs and source paths.
- Short and dense: target under 300 lines per skill. No marketing, no basics on Rust or Laravel.

`laravel-rust-core` is the entry point: it must stay short, list the top 10 traps, and point to the other skills.

`rules/AGENTS.md`, `rules/CLAUDE.md` and the Cursor rule: a condensed version (top traps + canonical snippets + "always run `cargo check` after edits"). Generate them from the skills with a script if possible, so there is a single source of truth.

Stop and send me 2 skills (core + ORM) for review before writing the rest.

## Phase 5: Compile-test harness for skills

1. `tests/skills-compile/`: a script or Rust test that extracts every ```` ```rust ```` block from `skills/**/SKILL.md`, places it in a scaffold project pinned to the version in `KIT_VERSION.md`, and runs `cargo check`.
2. Support annotations in code fences for snippets that are intentionally wrong (the "wrong" side of trap pairs): e.g. ```` ```rust,compile_fail ````. Those must **fail** to compile, so the test guarantees the trap is real.
3. Support fragments: ```` ```rust,fragment ```` is wrapped in a function or module template.
4. Add a GitHub Actions workflow that runs this on push, plus a weekly job that tests against the latest `laravel-rust` release and opens an issue if something breaks (that is how the kit keeps up with the 0.x API changes).

## Phase 6: MCP server (`mcp/`)

Written in Rust with the official Rust MCP SDK (check the current crate name and API in its docs before using it, do not rely on memory). Single static binary, stdio transport.

Tools:

1. `laravel_rust_version`: reads `Cargo.lock` from the current project and returns the resolved `laravel-rust` version and sub-crate versions.
2. `lookup_symbol(name)`: returns the exact signature, doc comment and source location of a public item (struct, trait, fn, method, macro) **for the version installed in the project**. Implementation: parse sources from `~/.cargo/registry/src/` with `syn`, build an index, and cache it per version.
3. `list_module(path)`: lists the public items of a module (e.g. `laravel::database::eloquent`).
4. `search_docs(query)`: searches a local snapshot of the official docs (bundled at build time, with a script to refresh it). Returns relevant sections with URLs.
5. `check_traps(code)`: runs simple pattern checks on a snippet against the Phase 2 trap list (e.g. facade-style calls, `dd!`) and returns warnings with the correct alternative. Keep it heuristic and honest about its limits.

Requirements:
- Read-only. No network access at runtime.
- Fast: index build under a few seconds, lookups under 50 ms.
- Tests for each tool on the real crate sources.
- Document Claude Code setup in the README (`claude mcp add ...`) and Cursor setup.

## Phase 7: Evaluation and demo

1. Reuse the 5 tasks from Phase 2. Run each task twice in fresh agent sessions: **without** the kit and **with** the kit installed.
2. Measure: `cargo check` errors on first attempt, number of iterations to compile, hallucinated APIs (count), whether the tests pass.
3. Save the results in `eval/RESULTS.md` with a before/after table. Be strictly honest: if the kit does not help on a task, say so and analyze why.
4. This table is the launch content, so keep the raw logs.

## Phase 8: README and release prep

README sections: the problem (one paragraph with a real hallucination example from the eval), 30-second install, what is in the kit, before/after results, targeted version and update policy, contributing (how to add a trap), license.

`scripts/install.sh`: copies the skills into `.claude/skills/` of a target project, the rules to the project root, and prints the MCP setup command. Idempotent, no `sudo`.

Then stop: give me a final summary, the list of open issues, and the commands to push and publish. Do not push yourself.

## Definition of done

- [ ] Phase 0 report approved by me
- [ ] Every code block in the skills passes the compile harness (and `compile_fail` blocks really fail)
- [ ] MCP server builds as a single binary, every tool tested
- [ ] `eval/RESULTS.md` with real before/after numbers
- [ ] README, LICENSE, KIT_VERSION.md, install script, CI workflows
- [ ] No unverified API anywhere in the repo
