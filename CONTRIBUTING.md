# Contributing

```sh
git clone https://github.com/alpine-ronin/laravel-bento && cd laravel-bento
python3 tests/skills-compile/check.py                      # the skill's Rust blocks against laravel-rust 0.1.4
python3 tests/skills-compile/check.py rules README.md      # the rules' and the README's
python3 scripts/gen_rules.py --check                       # rules/ matches the skill
cargo fetch --manifest-path research/sandbox/Cargo.toml    # the crate sources the server's tests read
cargo test --manifest-path mcp/Cargo.toml
python3 scripts/scrub_paths.py --check                     # no local path in the files you publish
```

- Every API name in the repository is checked against the crate sources of the targeted release. Cite the file and
  line in your pull request; never write a name from memory.
- The skill is the single source: `rules/` is generated from it (`python3 scripts/gen_rules.py`), never edited.
- Run the change in a real agent session on a Laravel for Rust project, not only the tests, and say which agent.

## Adding a trap

1. Find it in a real run: a compile error the compiler's message does not fix, or code that compiles and misbehaves.
   Confirm the right API in the sources, under `~/.cargo/registry/src/*/laravel-rust-0.1.4/`.
2. Add it to its domain file in `skills/laravel-rust-traps/`: a `### N. ` heading, the wrong code in a
   `` ```rust,compile_fail,E0xxx `` block (or a plain block and an explanation when it compiles but is wrong), the fix
   in a `` ```rust `` block (`` ```rust,fragment `` for statements).
3. `python3 tests/skills-compile/check.py skills/laravel-rust-traps/<domain>.md` passes.
4. If it belongs in the top 10, edit the table in `SKILL.md`, then run `python3 scripts/gen_rules.py` and check
   `rules/`.
5. If a snippet can show it, add a check to `mcp/src/traps.rs` and its expected block to `mcp/tests/traps.rs` (a test
   fails for any check without one), then `cargo test --manifest-path mcp/Cargo.toml`.

A trap seen in an agent's output but not yet fixed is welcome as an issue: the code it wrote, the error, the version.
