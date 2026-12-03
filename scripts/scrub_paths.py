#!/usr/bin/env python3
"""Remove local paths (home directory, user name) from the files git would publish.

Usage: scrub_paths.py [--check] [PATH ...]

Files: those git tracks or would add (.gitignore honoured), under PATH or in the whole repository. Replacements come
from the machine running the script, so the user name is never written in the repository:
- the home directory (`/home/me`) -> `~`;
- Claude Code's encoded project directories (`-home-me-`) -> `-home-user-`;
- the owner and group columns of `ls -l` output (`me me`) -> `user user`.
Binary files are never changed; one that holds the home directory is reported and makes the script fail.

--check changes nothing: it exits 1 and lists every line holding any absolute home path (`/home/<name>/`,
`/Users/<name>/`, `C:\\Users\\<name>`) or, outside CI (where the user is a
generic `runner`), this machine's user name.
"""

import getpass
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ANY_HOME = re.compile(
    rb"/home/(?!user/)[A-Za-z0-9._-]+/"
    rb"|/Users/(?!user/)[A-Za-z0-9._-]+/"
    rb"|[A-Za-z]:(?:\\\\|\\)Users(?:\\\\|\\)(?!user\b)[A-Za-z0-9._-]+"
)


def files(paths):
    out = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *paths],
        cwd=ROOT, check=True, capture_output=True,
    ).stdout
    return [ROOT / p for p in out.decode().split("\0") if p and (ROOT / p).is_file()]


def replacements():
    home = str(Path.home()).rstrip("/")
    user = getpass.getuser()
    return home.encode(), [
        (re.compile(re.escape(home.encode()) + rb"(?![A-Za-z0-9._-])"), b"~"),
        (re.compile(re.escape(home.replace("/", "-").encode()) + rb"-"), b"-home-user-"),
        (re.compile(rb"\b" + re.escape(user.encode()) + rb"(\s+)" + re.escape(user.encode()) + rb"\b"),
         rb"user\1user"),
    ], None if os.environ.get("CI") else re.compile(rb"\b" + re.escape(user.encode()) + rb"\b")


def is_binary(data):
    return b"\0" in data[:8192]


def main():
    args = sys.argv[1:]
    check = "--check" in args
    paths = [a for a in args if a != "--check"]
    home, rules, user_word = replacements()

    changed, leaks = 0, []
    for path in files(paths):
        data = path.read_bytes()
        rel = path.relative_to(ROOT)
        if is_binary(data):
            if home in data:
                leaks.append(f"{rel}: binary file holds the home directory")
            continue
        if check:
            for number, line in enumerate(data.splitlines(), 1):
                if ANY_HOME.search(line) or (user_word and user_word.search(line)):
                    leaks.append(f"{rel}:{number}: {line[:120].decode(errors='replace')}")
            continue
        new = data
        for pattern, replacement in rules:
            new = pattern.sub(replacement, new)
        if new != data:
            path.write_bytes(new)
            changed += 1

    if not check:
        print(f"scrubbed {changed} files")
    for leak in leaks[:50]:
        print(leak, file=sys.stderr)
    if len(leaks) > 50:
        print(f"... {len(leaks) - 50} more", file=sys.stderr)
    return 1 if leaks else 0


if __name__ == "__main__":
    sys.exit(main())
