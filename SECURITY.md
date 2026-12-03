# Security

`bento-mcp` is a read-only server: it reads the project's `Cargo.lock` and the crate sources in the cargo registry,
and never writes a file, runs a command or opens a connection. `bento-mcp init` writes only the files listed in the
README, inside the project, and never overwrites an `AGENTS.md` or `CLAUDE.md` it did not write. The installers
install only a binary whose SHA-256 matches its release.

A way to make the server write, run or connect, to read outside the project and the cargo registry, to make `init`
write elsewhere or overwrite your files, or to make an installer accept another binary, is a vulnerability. So is a
fix in the skill or the rules that introduces a security flaw in the code an agent writes from it.

Report it privately through GitHub's *Report a vulnerability* (Security tab of the repository), not in a public
issue.
