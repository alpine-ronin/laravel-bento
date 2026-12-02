#!/usr/bin/env python3
"""Generate the condensed rules files from the laravel-rust-traps skill (the single source).

Writes rules/AGENTS.md, rules/CLAUDE.md and rules/cursor/laravel-rust.mdc from:
- skills/laravel-rust-traps/SKILL.md: the version (title), the "Top 10" table and the "Also frequent" paragraph;
- the first compiling ```rust block under each trap listed in SNIPPETS, copied verbatim with its fence, so the rules
  can be compile-checked with tests/skills-compile/check.py rules/.

Output is deterministic: rerunning gives no diff. `--check` writes nothing and exits 1 if a file is out of date.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILL_DIR = ROOT / "skills" / "laravel-rust-traps"
RULES_DIR = ROOT / "rules"

# (domain file, trap number): the canonical patterns worth having without the skill installed.
SNIPPETS = [
    ("orm.md", 1),
    ("orm.md", 2),
    ("migrations.md", 1),
    ("routing.md", 1),
    ("requests.md", 1),
    ("auth.md", 5),
    ("queues.md", 1),
    ("testing.md", 1),
]

GENERATED = "Generated from skills/laravel-rust-traps by scripts/gen_rules.py: edit the skill, not this file."


def fail(message):
    sys.exit(f"gen_rules: {message}")


def section(text, heading, source):
    """Body of the `## heading` section, without the heading line."""
    match = re.search(rf"^## {re.escape(heading)}\n(.*?)(?=^## |\Z)", text, re.S | re.M)
    if not match:
        fail(f"{source}: no '## {heading}' section")
    return match.group(1).strip()


def skill_parts():
    path = SKILL_DIR / "SKILL.md"
    text = path.read_text()
    title = re.search(r"^# (.+)$", text, re.M)
    version = re.search(r"\(laravel-rust ([0-9.]+)\)", title.group(1)) if title else None
    if not version:
        fail(f"{path}: no '(laravel-rust X.Y.Z)' in the title")
    top = section(text, "Top 10", path)
    table = "\n".join(line for line in top.splitlines() if line.startswith("|"))
    also = re.search(r"^Also frequent:.*?(?=\n\n|\Z)", text, re.S | re.M)
    if not table or not also:
        fail(f"{path}: Top 10 table or 'Also frequent' paragraph missing")
    return version.group(1), table, also.group(0)


def snippet(file_name, number):
    path = SKILL_DIR / file_name
    text = path.read_text()
    match = re.search(rf"^### {number}\. (.+?)\n(.*?)(?=^### |^## |\Z)", text, re.S | re.M)
    if not match:
        fail(f"{path}: no trap '### {number}.'")
    heading, body = match.groups()
    for block in re.finditer(r"^```(rust[^\n]*)\n.*?^```$", body, re.S | re.M):
        if "compile_fail" not in block.group(1).split(","):
            return heading, block.group(0)
    fail(f"{path}: trap {number} has no compiling rust block")


def body(version, table, also):
    parts = [
        f"These rules apply to code using Laravel for Rust (the `laravel-rust` crate, imported as `laravel`), "
        f"version {version}. It looks like PHP Laravel and is not: no facades, no global helpers, no string column "
        f"names, no `up`/`down`, no lazy relations.",
        "## Always",
        "- Run `cargo check` (and `cargo test` when tests exist) after every edit; fix every error and warning, an "
        "unused future is a bug.\n"
        "- Never invent a name. Check the crate's docs (`~/.cargo/registry/src/*/laravel-rust-"
        f"{version}/docs/`) or source before using an API you are not sure of.\n"
        "- Write `laravel::Result<T>`: `Result` is not in `laravel::prelude`.\n"
        "- When the `laravel-rust-traps` skill is installed (`.claude/skills/laravel-rust-traps/`), read its domain "
        "file before writing that kind of code.",
        "## Top 10 traps",
        table,
        also,
        "## Canonical patterns",
        "Each block compiles against laravel-rust " + version + ".",
    ]
    for file_name, number in SNIPPETS:
        heading, block = snippet(file_name, number)
        parts.append(f"### {heading}\n\n{block}")
    return "\n\n".join(parts) + "\n"


def outputs():
    version, table, also = skill_parts()
    text = body(version, table, also)
    title = f"# Laravel for Rust ({version})"
    description = f"Laravel for Rust (laravel-rust {version}) traps and canonical patterns"
    return {
        RULES_DIR / "AGENTS.md": f"{title}\n\n<!-- {GENERATED} -->\n\n{text}",
        RULES_DIR / "CLAUDE.md": f"{title}\n\n<!-- {GENERATED} -->\n\n{text}",
        RULES_DIR / "cursor" / "laravel-rust.mdc": (
            f"---\ndescription: {description}\nglobs: **/*.rs,**/Cargo.toml\nalwaysApply: false\n---\n\n"
            f"{title}\n\n<!-- {GENERATED} -->\n\n{text}"
        ),
    }


def main():
    check = sys.argv[1:] == ["--check"]
    if sys.argv[1:] and not check:
        sys.exit("usage: gen_rules.py [--check]")
    stale = []
    for path, content in outputs().items():
        current = path.read_text() if path.exists() else None
        if current == content:
            continue
        stale.append(path.relative_to(ROOT))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
    if check and stale:
        sys.exit("gen_rules: out of date: " + ", ".join(map(str, stale)))
    print(("up to date" if not stale else "written: " + ", ".join(map(str, stale))))


if __name__ == "__main__":
    main()
