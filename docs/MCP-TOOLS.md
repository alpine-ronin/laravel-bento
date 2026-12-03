# MCP tools

`bento-mcp` serves five read-only tools over stdio. Every answer comes from the `laravel-rust` version the project's
`Cargo.lock` resolves (the first `Cargo.lock` in the project or one of its parents, so a workspace member uses the
workspace's), read from the crate sources in the cargo registry (`$CARGO_HOME`, by default `~/.cargo`). Run
`cargo fetch` once in the project so they are there. No tool writes a file or opens a connection.

Answers are JSON. Each one carries `laravel_rust`, the version it was answered from.

## `laravel_rust_version`

No arguments. Returns the lock file used, the resolved `laravel-rust` version, and every `laravel-rust` sub-crate
with its version and, when fetched, the directory of its sources. Call it first: the API changes between 0.x
releases.

## `lookup_symbol`

| Argument | |
|---|---|
| `name` | A name (`Model`, `paginate`), a path (`laravel::model::Model`), a type and member (`Builder::paginate`) or a macro (`create!`, `#[model]`). Case-insensitive on the name |

Returns up to 10 matches, each with its kind, the `laravel::` paths to import it from, its signature, doc comment,
`file:line` in the crate sources and, for a type, its members; `total` counts the matches before the limit. When
nothing matches, `suggestions` lists close names.

Items that macros generate (the `query`, `create` or column methods `#[model]` adds to a struct) are not indexed: look
up the macro and read its doc.

## `list_module`

| Argument | |
|---|---|
| `path` | A public module of the `laravel` crate: `laravel::model` or `model`. Start with `laravel` or `laravel::prelude` |

Returns what the module exports (submodules, macros, traits, types, functions), each with its path and the first
paragraph of its doc.

## `search_docs`

| Argument | |
|---|---|
| `query` | Words to look for: `route model binding`, `fake queue`, `with_count` |
| `limit` | Number of sections, 5 by default, at most 20 |

Searches the guides shipped in the crate (`docs/*.md`, the pages of laravel.com/rust/docs) and returns the
best-matching sections: file, line, heading, laravel.com URL, score and the section's Markdown (`truncated` when cut).
The URLs show the latest release, which can differ from the locked one: the returned text is the locked version's.

## `check_traps`

| Argument | |
|---|---|
| `code` | Rust code: a whole file, some items or a few statements |

Checks the snippet for the known traps (PHP Laravel habits and framework pitfalls: facades, `Model::create(&[..])`,
where-chains, `Path<T>`, `impl Migration`, `Result<T>` from the prelude, `dispatch()` or `attempt()` without
`.await`, `let _ = fake()`, ...). Each warning has the rule, the line and its code, the problem, the fix and the skill
file to read; `checked` is the number of rules run.

The checks are textual: they do not compile the code, can give false positives, and miss type-level mistakes,
relations read without `with`/`load`, unregistered migration files and anything spread across files. Run it on code
you wrote, then compile.
