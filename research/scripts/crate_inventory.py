"""Print a Markdown inventory of the laravel-rust sub-crates found in the given source directories."""
import pathlib
import re
import json
import subprocess
import sys


def metadata(root: pathlib.Path) -> dict:
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline", "--manifest-path", str(root / "Cargo.toml")],
        check=True, capture_output=True, text=True,
    ).stdout
    return json.loads(out)["packages"][0]


def public_items(lib: pathlib.Path, proc_macro: bool) -> list[str]:
    lines = lib.read_text().splitlines()
    out = []
    if proc_macro:
        for i, line in enumerate(lines):
            m = re.match(r"\s*#\[proc_macro(_derive|_attribute)?(\((\w+))?", line)
            if not m:
                continue
            kind = {None: "fn-like", "_derive": "derive", "_attribute": "attribute"}[m.group(1)]
            name = m.group(3)
            if not name:
                for nxt in lines[i + 1 : i + 6]:
                    f = re.match(r"\s*pub fn (\w+)", nxt)
                    if f:
                        name = f.group(1)
                        break
            out.append(f"`{name}` ({kind}, L{i + 1})")
        return out
    for i, line in enumerate(lines):
        m = re.match(r"pub mod (\w+)", line)
        if m:
            out.append(f"`{m.group(1)}` (L{i + 1})")
    return out


rows = {}
for d in sys.argv[1:]:
    root = pathlib.Path(d)
    pkg = metadata(root)
    target = next(t for t in pkg["targets"] if {"lib", "proc-macro"} & set(t["kind"]))
    lib = pathlib.Path(target["src_path"])
    proc_macro = "proc-macro" in target["kind"]
    items = public_items(lib, proc_macro)
    feats = sorted(k for k in pkg["features"] if k != "default")
    rel = f"{root.name}/{lib.relative_to(root)}"
    rows[pkg["name"]] = (pkg["name"], (pkg["description"] or "").strip(), rel, items, feats)

for name, desc, rel, items, feats in sorted(rows.values()):
    print(f"### {name}\n")
    print(f"- Role: {desc}")
    print(f"- Entry: `{rel}`")
    print(f"- {'Proc macros' if 'macros' in name else 'Public modules'}: {', '.join(items) or 'none at top level (see entry file)'}")
    if feats:
        print(f"- Features: {', '.join(f'`{f}`' for f in feats)}")
    print()
