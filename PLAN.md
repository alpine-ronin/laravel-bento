# Plan: bento, a Laravel Rust agent kit

Decision (Phase 0, 2026-12-02): pivot. The official skeleton (`laravel/rust`) already ships `AGENTS.md` and 7 skills.
The kit focuses on what is missing: an MCP server for version-accurate symbols and docs, one compile-tested traps
skill that complements the official skills, condensed rules for non-skeleton projects, and a three-way eval
(no kit / official skills / official + kit). The repo is `alpine-ronin/bento` (this directory).

Toolchain: `~/.cargo/bin` is not on the shell PATH; prefix commands with `export PATH=$HOME/.cargo/bin:$PATH`.

## Step 1.1: Sandbox and crate inventory
- Goal: a minimal app on the latest `laravel-rust` compiles and runs; the sub-crates are listed with role and main
  public modules; check whether `docs-path.sh` from the official skeleton works on a crates.io install.
- Done when: `cargo run` in `research/sandbox` serves a route; `research/crates.md` exists with every sub-crate and
  citations; the docs-path result is recorded in `research/gaps.md`.
- Handoff:

## Step 1.2: Docs map
- Goal: `research/docs-map.md`, one section per official docs page (67 pages), key APIs and links.
- Done when: every page in the docs nav has a section.
- Handoff:

## Step 1.3: Domain notes, part 1
- Goal: `research/<domain>.md` for bootstrap/config, routing/handlers/middleware, requests/validation/responses,
  ORM/queries/relationships, migrations/seeding.
- Done when: the five files exist with exact signatures and `crate/path/file.rs:line` citations.
- Handoff:

## Step 1.4: Domain notes, part 2
- Goal: auth, views/Inertia, queues/jobs/scheduling/workflows, testing, errors/logging, CLI; finish `research/gaps.md`.
- Done when: the six files exist with citations; gaps.md lists missing/undocumented/unstable items.
- Handoff:

## Step 2: Trap inventory (STOP for review)
- Goal: `research/traps.md` table + `research/baseline/` (5 tasks, fresh agent without kit, `cargo check` errors).
- Done when: top 20 traps ranked by frequency x severity are presented to the user.
- Handoff:
