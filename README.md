# bento: a Laravel Rust agent kit

Tools that help coding agents write correct [Laravel for Rust](https://github.com/laravel/rust) code: a
compile-tested traps skill, condensed rules for projects that do not start from the official skeleton, and an MCP
server for version-accurate symbol lookups.

The official skeleton (`laravel/rust`) already ships `AGENTS.md` and seven skills under `.agents/skills/`. This kit
complements them; it does not replace them.

## Targeted version

`laravel-rust` 0.1.4. See [KIT_VERSION.md](KIT_VERSION.md) for the update policy and changelog.

## MCP server

`bento-mcp` is a read-only stdio server that answers from the `laravel-rust` version locked in your project's
`Cargo.lock`, using the sources and docs already in your cargo registry (`$CARGO_HOME`, default `~/.cargo`). It needs
no network. Tools:

- `laravel_rust_version`: the locked `laravel-rust` and its sub-crates.
- `lookup_symbol`: a type, function, macro or method with its signature, doc and `laravel::*` path.
- `list_module`: what a module such as `laravel::model` exports.
- `search_docs`: the crate's `docs/`, with links to laravel.com.
- `check_traps`: warns about known traps in a snippet.

Build it (Rust 1.88 or newer), which gives a single 7.5 MB binary:

```sh
cargo build --release --manifest-path mcp/Cargo.toml
# binary: mcp/target/release/bento-mcp
```

The project is the server's working directory, or the directory given with `--project <dir>`. Run `cargo fetch` in
the project once so the locked sources are in the registry.

### Claude Code

From your project directory:

```sh
claude mcp add bento -- /path/to/bento/mcp/target/release/bento-mcp
```

### Cursor

In `.cursor/mcp.json` at the project root:

```json
{
  "mcpServers": {
    "bento": {
      "command": "/path/to/bento/mcp/target/release/bento-mcp",
      "args": ["--project", "${workspaceFolder}"]
    }
  }
}
```

## Eval

`eval/tasks/` holds five tasks (JSON CRUD, session auth, relations, queued job, feature tests). Each is run with no
kit, with the official skills, and with the official skills plus this kit.

## License

MIT, see [LICENSE](LICENSE).
