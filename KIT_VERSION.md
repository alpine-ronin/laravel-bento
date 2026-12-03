# Kit version

Targets `laravel-rust` **0.1.4** (crates.io). Every code example in `skills/` is checked against this version.

Update policy: when a new `laravel-rust` release ships, the compile-test harness runs against it; the kit version
follows the framework version it was checked against.

## Changelog

### Unreleased (targets 0.1.4)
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
