# How domain notes are written

Sources, under `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/` (call it `$REG`):
- `research/docs-map.md` (repo): per-page summary of the shipped docs, with `docs/<page>.md:<line>` citations. Start
  here to know which APIs matter.
- The docs: `$REG/laravel-rust-0.1.4/docs/<page>.md`.
- The code: `$REG/laravel-rust-0.1.4/src/` (umbrella re-exports, `laravel::*`) and the sub-crates
  `$REG/laravel-rust-<name>-0.1.4/src/`. `research/crates.md` maps each `laravel::*` module to its sub-crate.

Rules:
- Every signature is copied from the source, found with `grep -n`, never written from memory, from PHP Laravel or
  from another Rust framework (axum, sqlx, ...). If the docs and the source disagree, the source wins and the
  disagreement goes under "Docs vs source".
- Cite source as `<crate-dir>/<path>:<line>` relative to `$REG`, e.g. `laravel-rust-http-0.1.4/src/routing/router.rs:42`
  (the line of the `pub fn` / `pub struct` / `macro` definition). Cite docs as `docs/<page>.md:<line>`. Put the
  citation(s) on the same line as the backticked item; a line may carry both a source and a docs citation.
- Give the public path an app uses (`laravel::routing::Router`), and the defining crate path in the citation. Check
  the re-export in `laravel-rust-0.1.4/src/<module>.rs` and say if an item is only reachable through the prelude or
  not re-exported at all.
- Proc macros: list accepted arguments/attributes as parsed in the macro crate (cite the parser), plus what they
  generate if it matters to the user (traits implemented, functions added).
- Generic bounds, `async`, `Result` types and lifetimes matter: copy them whole. Trim long bodies, never signatures.
- Dense notes for an expert reader. No prose about what Laravel is. Code blocks only when copied verbatim from docs
  or source (cite above the block).

Shape of `research/domains/<domain>.md`:

```markdown
# <Domain> (laravel-rust 0.1.4)

Docs pages: <page>.md, ... Crates: <crate dirs>.

## <Topic>          (one per concept: e.g. Router, route macros, groups, named routes)
- `laravel::path::Item` — `exact signature` — what it does, constraints. <source citation> <docs citation>
- ...

## Canonical example: <what> (`<page>.md`)
<shortest complete pattern from that docs page, verbatim, cited; or "none in docs". The `(`<page>.md`)` suffix is
how check_citations.py knows which page the code block must match: one heading per page.>

## Traps
- Things an agent writing this from PHP-Laravel or axum habits would get wrong, each grounded in a citation
  (wrong import path, missing feature flag, sync vs async, ownership, macro argument syntax, missing trait bound).

## Docs vs source
- Disagreements, items in the source but undocumented, `#[doc(hidden)]`, unstable/experimental markers. "none" if none.
```

Check before finishing:
`python3 research/scripts/check_source_citations.py $REG research/domains/<domain>.md` (source citations) and
`python3 research/scripts/check_citations.py $REG/laravel-rust-0.1.4/docs research/domains/<domain>.md` (docs citations).
Fix every ABSENT line, or keep it only when it is a deliberate contrast (PHP name, placeholder) and say so in the report.
