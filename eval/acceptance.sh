#!/usr/bin/env bash
# Run the hidden acceptance tests of a task in a project directory.
# Usage: eval/acceptance.sh <task> <project-dir> [output-file]
# Copies eval/acceptance/<task>.rs to <project-dir>/tests/acceptance.rs and runs it; exit status is cargo's.
set -euo pipefail
task=$1 project=$2 out=${3:-/dev/stdout}
eval_dir=$(cd "$(dirname "$0")" && pwd)
src=$eval_dir/acceptance/$task.rs
[[ -f $src ]] || { echo "no acceptance tests for task '$task'" >&2; exit 2; }
export PATH=$HOME/.cargo/bin:$PATH
cat "$eval_dir/acceptance/support.rs" "$src" >"$project/tests/acceptance.rs"
cd "$project"
cargo test --offline --test acceptance >"$out" 2>&1
