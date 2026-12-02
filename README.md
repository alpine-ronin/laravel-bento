# bento: a Laravel Rust agent kit

Tools that help coding agents write correct [Laravel for Rust](https://github.com/laravel/rust) code: a
compile-tested traps skill, condensed rules for projects that do not start from the official skeleton, and an MCP
server for version-accurate symbol lookups.

The official skeleton (`laravel/rust`) already ships `AGENTS.md` and seven skills under `.agents/skills/`. This kit
complements them; it does not replace them.

## Targeted version

`laravel-rust` 0.1.4. See [KIT_VERSION.md](KIT_VERSION.md) for the update policy and changelog.

## Eval

`eval/tasks/` holds five tasks (JSON CRUD, session auth, relations, queued job, feature tests). Each is run with no
kit, with the official skills, and with the official skills plus this kit.

## License

MIT, see [LICENSE](LICENSE).
