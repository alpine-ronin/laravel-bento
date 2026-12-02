"""Check `<crate>-<version>/<path>:<line>` source citations in research notes against the registry sources.

For every line outside code blocks that cites a source file, each backticked identifier-like token on that line must
appear in a cited file within WINDOW lines of the cited line. A name found elsewhere in the file counts as imprecise
(listed with -v); a name absent from the cited files is a failure. Docs citations (`docs/<page>.md:<line>`) are left
to check_citations.py. Exit code 1 on any failure.

Usage: check_source_citations.py <registry-src-dir> [-v] <notes.md>...
"""
import pathlib
import re
import sys

WINDOW = 15
CITATION = re.compile(r"((?:laravel|inertia)[\w-]*-\d+\.\d+\.\d+/[\w./-]+\.(?:rs|toml|orig)):(\d+)(?:-(\d+))?")
CODE = re.compile(r"`([^`]+)`")
IDENT = re.compile(r"[A-Za-z_][\w:]*(?:!|\(|::|<)?")


def tokens(code: str) -> list[str]:
    out = []
    for raw in IDENT.findall(code):
        name = [part for part in raw.rstrip("(<").split("::") if part][-1].rstrip("!")
        if len(name) >= 3 and not name.endswith((".rs", ".md")):
            out.append(name)
    return out


def main() -> int:
    root = pathlib.Path(sys.argv[1])
    verbose = "-v" in sys.argv
    files: dict[str, list[str]] = {}
    failures = checked = imprecise = cited = 0
    for note in [a for a in sys.argv[2:] if a != "-v"]:
        in_fence = False
        for n, line in enumerate(pathlib.Path(note).read_text().splitlines(), 1):
            if line.lstrip().startswith("```"):
                in_fence = not in_fence
                continue
            cites = CITATION.findall(line)
            if in_fence or not cites:
                continue
            haystack, whole = "", ""
            for path, start, end in cites:
                cited += 1
                text = files.setdefault(path, (root / path).read_text().splitlines() if (root / path).is_file() else [])
                lo, hi = int(start), int(end or start)
                if not text:
                    print(f"{note}:{n}: missing file {path}")
                    failures += 1
                    continue
                if hi > len(text):
                    print(f"{note}:{n}: {path}:{hi} is past the end ({len(text)} lines)")
                    failures += 1
                haystack += "\n".join(text[max(lo - 1 - WINDOW, 0) : hi + WINDOW]) + "\n"
                whole += "\n".join(text) + "\n"
            spans = [c for c in CODE.findall(line) if not CITATION.search(c) and "docs/" not in c]
            for name in sorted({t for c in spans for t in tokens(c)}):
                checked += 1
                if name in haystack:
                    continue
                if name in whole:
                    imprecise += 1
                    if verbose:
                        print(f"{note}:{n}: imprecise: `{name}` is in the file but not near the cited line")
                    continue
                print(f"{note}:{n}: ABSENT: `{name}` not in {', '.join(sorted({p for p, _, _ in cites}))}")
                failures += 1
    print(f"{cited} citations, checked {checked} names, {imprecise} imprecise, {failures} absent")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
