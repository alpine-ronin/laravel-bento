# How docs-map sections are written

Source: the Markdown docs shipped in `laravel-rust` 0.1.4, at
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.1.4/docs/`.
Cite them as `docs/<page>.md:<line>`. Public URL of a page: `https://laravel.com/rust/docs/<page>` (no `.md`).

Rules:
- Read each assigned page in full. Report only what the page says: no API from memory, from PHP Laravel or from other
  Rust frameworks. Copy names, signatures, macros, attributes, feature flags and commands exactly as written.
- Every API line carries the `docs/<page>.md:<line>` where it appears (the line of the code block or sentence).
- Dense notes for an expert reader, no prose summaries of what Laravel is.

One section per page, in the order given, with this shape:

```markdown
## <Page title> (`<page>.md`)

URL: https://laravel.com/rust/docs/<page>

- Purpose: one line.
- Key APIs: bullets of `exact::path::Item`, `fn signature`, `#[attribute]`, `macro!` with a few words each + citation.
- Canonical pattern: the shortest code from the page showing the main usage, copied verbatim, with its citation.
- Feature flags / setup: Cargo features, env vars, console commands the page requires + citations. "none" if none.
- Differs from PHP Laravel: bullets the page itself states or that its code makes obvious (facade absent, typed
  struct instead of array, etc.) + citations. Leave out anything not grounded in the page.
- Notes: unstable, experimental, "not yet supported", TODO or caveats the page mentions + citations. "none" if none.
- See also: other pages it links to.
```
