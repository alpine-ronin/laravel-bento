#!/usr/bin/env python3
"""Compile-test the Rust code blocks of the kit's Markdown files.

Usage: check.py [FILE_OR_DIR ...]      (default: skills/, every *.md under it)

Fence annotations (comma separated after `rust`):
  ```rust                    a module file: must compile.
  ```rust,fragment           statements: wrapped in `async fn() -> laravel::Result<()>`, must compile.
  ```rust,compile_fail       must fail to compile on its own (the wrong side of a trap pair).
  ```rust,compile_fail,E0599 ... and the output must contain each listed error code.
Blocks may declare `laravel::db::migrations!(fn migrations = "database/migrations");`: the scaffold has that
directory, empty.
`compile_fail` and `fragment` combine. Any other annotation is an error, so typos never skip a block.

The scaffold depends on the `laravel-rust` version in KIT_VERSION.md, with Cargo.lock pinned by the lock file next
to this script. LARAVEL_RUST_VERSION overrides the version (for example `*` for the latest release) and drops the
lock. CARGO_TARGET_DIR is honoured; reuse an existing target dir to skip building the dependencies.
"""

import os
import re
import shutil
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
WORK = HERE / "work"
LOCK = HERE / "Cargo.lock"

OPEN_FENCE = re.compile(r"^(?P<indent>[ \t]*)(?P<ticks>`{3,})rust(?P<info>[^`\n]*)$")
ERROR_CODE = re.compile(r"^E\d{4}$")
FRAGMENT_HEAD = "async fn __fragment() -> laravel::Result<()> {\n"
FRAGMENT_TAIL = "\n    #[allow(unreachable_code)]\n    Ok(())\n}\n"

CARGO_TOML = """[package]
name = "skills-compile"
version = "0.0.0"
edition = "2024"
publish = false

[lib]
path = "src/lib.rs"

[dependencies]
laravel-rust = {{ version = "{version}", features = ["database-sqlite"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"

[dev-dependencies]
tokio = {{ version = "1", features = ["macros", "rt-multi-thread"] }}
"""


@dataclass
class Block:
    path: Path
    line: int  # line of the opening fence in the Markdown file
    code: str
    fragment: bool = False
    compile_fail: bool = False
    codes: list = field(default_factory=list)

    @property
    def where(self):
        return f"{self.path.relative_to(ROOT) if self.path.is_relative_to(ROOT) else self.path}:{self.line}"

    @property
    def module(self):
        slug = re.sub(r"[^a-z0-9]+", "_", self.path.stem.lower()).strip("_")
        return f"b_{slug}_l{self.line}"

    def source(self):
        if not self.fragment:
            return self.code
        return FRAGMENT_HEAD + self.code + FRAGMENT_TAIL

    def md_line(self, rs_line):
        offset = FRAGMENT_HEAD.count("\n") if self.fragment else 0
        return self.line + rs_line - offset


def parse(path):
    """Yield the rust blocks of one Markdown file; raise ValueError on a bad annotation or an unclosed fence."""
    lines = path.read_text().splitlines()
    i = 0
    while i < len(lines):
        m = OPEN_FENCE.match(lines[i])
        if not m:
            i += 1
            continue
        start, indent, ticks = i + 1, m["indent"], m["ticks"]
        block = Block(path, start, "")
        for word in filter(None, (w.strip() for w in m["info"].split(","))):
            if word == "fragment":
                block.fragment = True
            elif word == "compile_fail":
                block.compile_fail = True
            elif ERROR_CODE.match(word):
                block.codes.append(word)
            else:
                raise ValueError(f"{block.where}: unknown annotation {word!r}")
        if block.codes and not block.compile_fail:
            raise ValueError(f"{block.where}: error codes need compile_fail")
        body = []
        i += 1
        while i < len(lines) and not re.match(rf"^[ \t]*{ticks}`*[ \t]*$", lines[i]):
            body.append(lines[i][len(indent):] if lines[i].startswith(indent) else lines[i].lstrip())
            i += 1
        if i == len(lines):
            raise ValueError(f"{block.where}: unclosed fence")
        block.code = "\n".join(body) + "\n"
        yield block
        i += 1


def kit_version():
    m = re.search(r"Targets `laravel-rust` \*\*([0-9][^*]*)\*\*", (ROOT / "KIT_VERSION.md").read_text())
    if not m:
        sys.exit("KIT_VERSION.md: no 'Targets `laravel-rust` **x.y.z**' line")
    return m[1]


def prepare_scaffold():
    override = os.environ.get("LARAVEL_RUST_VERSION")
    version = override or f"={kit_version()}"
    (WORK / "src").mkdir(parents=True, exist_ok=True)
    # `migrations!(fn migrations = "database/migrations")` reads this directory at compile time; empty is enough.
    (WORK / "database" / "migrations").mkdir(parents=True, exist_ok=True)
    (WORK / "Cargo.toml").write_text(CARGO_TOML.format(version=version))
    lock = WORK / "Cargo.lock"
    if override:
        lock.unlink(missing_ok=True)
    elif LOCK.exists():
        shutil.copyfile(LOCK, lock)
    return version, not override and LOCK.exists()


def cargo_check(blocks, locked):
    """Write the blocks as modules of the scaffold lib and run cargo check; return (ok, output)."""
    src = WORK / "src"
    for old in src.glob("*.rs"):
        old.unlink()
    lib = []
    for b in blocks:
        (src / f"{b.module}.rs").write_text(b.source())
        lib.append(f"#[allow(unused)]\nmod {b.module};\n")
    (src / "lib.rs").write_text("".join(lib))
    # The output is parsed: no colour codes, even when CARGO_TERM_COLOR=always (set by rust-toolchain in CI).
    cmd = ["cargo", "check", "--tests", "--quiet", "--color", "never", "--message-format", "short"]
    if locked:
        cmd.append("--locked")
    run = subprocess.run(cmd, cwd=WORK, capture_output=True, text=True)
    return run.returncode == 0, run.stderr


def to_markdown(output, blocks):
    """Rewrite src/<module>.rs:L:C locations in cargo output as <file.md>:<line>."""
    by_module = {b.module: b for b in blocks}

    def repl(m):
        b = by_module.get(m[1])
        return f"{b.where.rsplit(':', 1)[0]}:{b.md_line(int(m[2]))}:{m[3]}" if b else m[0]

    return re.sub(r"src/(b_\w+)\.rs:(\d+):(\d+)", repl, output)


def errors_of(output):
    return [l for l in output.splitlines() if re.match(r"^\S.*: error", l) or l.startswith("error")]


def main(args):
    targets = [Path(a).resolve() for a in args] or [ROOT / "skills"]
    files = []
    for t in targets:
        if t.is_dir():
            files += sorted(t.rglob("*.md"))
        elif t.is_file():
            files.append(t)
        else:
            sys.exit(f"{t}: not found")
    try:
        blocks = [b for f in files for b in parse(f)]
    except ValueError as e:
        sys.exit(f"FAIL {e}")
    if not blocks:
        sys.exit("FAIL no rust blocks found")

    version, locked = prepare_scaffold()
    good = [b for b in blocks if not b.compile_fail]
    bad = [b for b in blocks if b.compile_fail]
    print(f"laravel-rust {version}: {len(files)} files, {len(good)} blocks that must compile, "
          f"{len(bad)} that must fail")
    failures = 0

    if good:
        ok, out = cargo_check(good, locked)
        if ok:
            print(f"ok   {len(good)} blocks compile")
        else:
            failures += 1
            print(f"FAIL blocks that must compile do not:")
            print("\n".join("     " + l for l in errors_of(to_markdown(out, good))))

    for b in bad:
        ok, out = cargo_check([b], locked)
        found = {c for c in b.codes if f"error[{c}]" in out}
        missing = [c for c in b.codes if c not in found]
        if ok:
            failures += 1
            print(f"FAIL {b.where}: compile_fail block compiles")
        elif not re.search(rf"src/{b.module}\.rs:\d+:\d+: error", out):
            # A lock, network or toolchain failure must not count as the expected failure.
            failures += 1
            print(f"FAIL {b.where}: cargo failed without an error in the block:\n{out}")
        elif missing:
            failures += 1
            print(f"FAIL {b.where}: fails, but without {', '.join(missing)}:")
            print("\n".join("     " + l for l in errors_of(to_markdown(out, [b]))))
        else:
            print(f"ok   {b.where}: fails as expected" + (f" ({', '.join(b.codes)})" if b.codes else ""))

    print("PASS" if not failures else f"FAIL {failures} check(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
