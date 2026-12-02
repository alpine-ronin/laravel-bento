"""Check `docs/<page>.md:<line>` citations in research notes against the docs shipped in the crate.

For every bullet or line that carries a citation, each backticked identifier-like token on that line must appear in the
cited docs page within WINDOW lines of the cited line. A name found elsewhere in the page counts as an imprecise
citation (listed with -v); a name absent from the cited pages is a failure. PHP names quoted as contrasts and
placeholders such as `cols` show up as failures too, so failures need a manual look. Exit code 1 on any failure.

Usage: check_citations.py <docs-dir> [-v] <notes.md>...
"""
import pathlib
import re
import sys

WINDOW = 25
CITATION = re.compile(r"docs/([\w-]+)\.md:(\d+)(?:-(\d+))?")
SOURCE_CITATION = re.compile(r"(?:laravel|inertia)[\w-]*-\d+\.\d+\.\d+/[\w./-]+:\d+")
CODE = re.compile(r"`([^`]+)`")
# Tokens worth checking: paths, calls, macros, attributes, types. Plain words and file names are skipped.
IDENT = re.compile(r"[A-Za-z_][\w:]*(?:!|\(|::|<)?")


def tokens(code: str) -> list[str]:
    out = []
    for raw in IDENT.findall(code):
        tok = raw.rstrip("(<")
        name = [part for part in tok.split("::") if part][-1].rstrip("!")
        if len(name) < 3 or name.endswith(".md"):
            continue
        out.append(name)
    return out


def main() -> int:
    docs = pathlib.Path(sys.argv[1])
    pages: dict[str, list[str]] = {}
    failures = checked = imprecise = 0
    verbose = "-v" in sys.argv
    for note in [a for a in sys.argv[2:] if a != "-v"]:
        in_fence = False
        for n, line in enumerate(pathlib.Path(note).read_text().splitlines(), 1):
            if line.lstrip().startswith("```"):
                in_fence = not in_fence
                continue
            cites = CITATION.findall(line)
            if in_fence or not cites:
                continue
            code_spans = [c for c in CODE.findall(line) if not CITATION.fullmatch(c)]
            names = {t for c in code_spans for t in tokens(c)}
            for page, start, end in cites:
                text = pages.setdefault(page, (docs / f"{page}.md").read_text().splitlines() if (docs / f"{page}.md").exists() else [])
                if not text:
                    print(f"{note}:{n}: missing page docs/{page}.md")
                    failures += 1
                    continue
                lo, hi = int(start), int(end or start)
                if hi > len(text):
                    print(f"{note}:{n}: docs/{page}.md:{hi} is past the end ({len(text)} lines)")
                    failures += 1
            # Names on a line that also cites source files are checked by check_source_citations.py.
            if not names or SOURCE_CITATION.search(line):
                continue
            haystack = ""
            for page, start, end in cites:
                text = pages.get(page) or []
                lo, hi = int(start), int(end or start)
                haystack += "\n".join(text[max(lo - 1 - WINDOW, 0) : hi + WINDOW])
            whole = "\n".join("\n".join(pages.get(p) or []) for p, _, _ in cites)
            for name in sorted(names):
                checked += 1
                if name in haystack:
                    continue
                if name in whole:
                    imprecise += 1
                    if verbose:
                        print(f"{note}:{n}: imprecise: `{name}` is in the page but not near the cited line")
                    continue
                print(f"{note}:{n}: ABSENT: `{name}` does not appear in {', '.join(sorted({p + '.md' for p, _, _ in cites}))}")
                failures += 1
    fence_failures = check_fences(docs, [a for a in sys.argv[2:] if a != "-v"])
    print(f"checked {checked} names, {imprecise} imprecise citations, {failures} absent, {fence_failures} non-verbatim code lines")
    return 1 if failures or fence_failures else 0


def check_fences(docs: pathlib.Path, notes: list[str]) -> int:
    """Every line of a code block must appear verbatim (ignoring indentation) in a page of its section."""
    failures = 0
    for note in notes:
        lines = pathlib.Path(note).read_text().splitlines()
        page_text = ""
        block: list[tuple[int, str]] | None = None
        for n, line in enumerate(lines, 1):
            heading = re.match(r"## .*\(`([\w-]+)\.md`\)", line)
            if heading:
                path = docs / f"{heading.group(1)}.md"
                page_text = path.read_text() if path.exists() else ""
                continue
            if line.lstrip().startswith("```"):
                if block is None:
                    block = []
                    continue
                for bn, code in block:
                    if code.strip() and code.strip() not in page_text and not code.strip().startswith(("//", "#", "...")):
                        print(f"{note}:{bn}: NOT VERBATIM: {code.strip()[:100]}")
                        failures += 1
                block = None
                continue
            if block is not None:
                block.append((n, line))
    return failures


if __name__ == "__main__":
    sys.exit(main())
