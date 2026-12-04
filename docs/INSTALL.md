# Installing bento

bento is one executable, `bento-mcp`: the MCP server, with the traps skill and the rules built in. It needs no
runtime; the server reads the crate sources that `cargo fetch` puts in your cargo registry.

## The installers

Linux and macOS (x86_64, aarch64), in `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.sh | sh                  # latest release
curl -fsSL https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.sh | sh -s -- 0.2.0     # a given release
curl -fsSL https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.sh | sh -s -- dev-main  # the main branch
```

`BENTO_VERSION` can give the version instead, and `BENTO_INSTALL_DIR=/usr/local/bin` installs elsewhere. The script
downloads the binary for your system from the [releases](https://github.com/alpine-ronin/laravel-bento/releases), checks it
against its SHA-256 and stops on a mismatch. It never uses `sudo`; if the directory is not on your `PATH`, it says
so.

Windows (x86_64), in PowerShell, in `%LOCALAPPDATA%\Programs\bento`, added to your user `PATH`:

```powershell
irm https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.ps1 | iex
$env:BENTO_VERSION = "0.2.0"; irm https://raw.githubusercontent.com/alpine-ronin/laravel-bento/main/install.ps1 | iex
```

`dev-main` installs the `edge` pre-release, rebuilt on every push to main: not for regular use.

## By hand

Download `bento-mcp-<os>-<arch>` and its `.sha256` from a release, check it (`sha256sum -c`, or
`shasum -a 256 -c` on macOS), make it executable and put it on your `PATH` as `bento-mcp`.

## From source

Rust 1.88 or newer:

```sh
git clone https://github.com/alpine-ronin/laravel-bento && cd laravel-bento
cargo build --release --locked --manifest-path mcp/Cargo.toml
# mcp/target/release/bento-mcp, about 7.5 MB
```

## In a project

```sh
bento-mcp init            # or bento-mcp init path/to/project
```

It writes the skill to `.claude/skills/laravel-rust-traps/`, the rules to `AGENTS.md`, `CLAUDE.md` (only when absent
or written by bento before) and `.cursor/rules/laravel-rust.mdc`, then prints the commands to connect the server.
It warns when the project locks another `laravel-rust` version than the one bento was checked against. Projects from
the official skeleton keep their own `AGENTS.md` and `CLAUDE.md`: the skill covers the same traps.

## Updating

Run the installer again, then `bento-mcp init` in each project: the skill is replaced whole, and the rules files
bento wrote are rewritten. `bento-mcp --version` prints the version and the `laravel-rust` release it targets.

## Uninstalling

Delete the binary (`~/.local/bin/bento-mcp`, or `%LOCALAPPDATA%\Programs\bento`), `claude mcp remove bento`, and in
each project `.claude/skills/laravel-rust-traps/`, `.cursor/rules/laravel-rust.mdc`, and `AGENTS.md`/`CLAUDE.md` if
bento wrote them (they say so in their first lines).
