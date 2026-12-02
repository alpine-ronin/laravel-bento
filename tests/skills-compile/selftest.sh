#!/usr/bin/env bash
# Self-test of the harness: pass.md must pass, every other fixture must fail.
set -u
here=$(cd "$(dirname "$0")" && pwd)
status=0
for f in "$here"/fixtures/*.md; do
    name=$(basename "$f")
    out=$(python3 "$here/check.py" "$f" 2>&1)
    code=$?
    if [ "$name" = pass.md ]; then want=0; else want=1; fi
    if { [ $want = 0 ] && [ $code = 0 ]; } || { [ $want = 1 ] && [ $code != 0 ]; }; then
        echo "ok   $name (exit $code)"
    else
        echo "FAIL $name: exit $code, expected $([ $want = 0 ] && echo 0 || echo non-zero)"
        echo "$out" | sed 's/^/     /'
        status=1
    fi
done
exit $status
