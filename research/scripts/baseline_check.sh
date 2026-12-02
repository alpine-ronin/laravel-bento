#!/usr/bin/env bash
# Runs cargo check on one baseline task dir, saves check.log there, prints errors grouped by file and message.
set -u
dir=$1
export PATH=$HOME/.cargo/bin:$PATH
target=$(cd "$(dirname "$0")/../sandbox" && pwd)/target
cd "$dir" || exit 2
CARGO_TARGET_DIR=$target cargo check --message-format short >/dev/null 2>check.log
echo "exit=$?"
grep -E '^[a-z].*: error' check.log | sed -E 's/^([^:]+):[0-9]+:[0-9]+: /\1: /' | sort | uniq -c | sort -rn
echo "errors: $(grep -cE '^[a-z].*: error' check.log)"
grep -E '^error' check.log | grep -v 'could not compile' | head -5
