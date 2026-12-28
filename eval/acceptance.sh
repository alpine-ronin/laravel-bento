#!/usr/bin/env bash
# Run the hidden acceptance tests of a task in a project directory.
# Usage: eval/acceptance.sh <task> <project-dir> [output-file]
# Copies eval/acceptance/<task>.rs to <project-dir>/tests/acceptance.rs and runs it, then eval/acceptance/<task>.sh
# <project-dir> when there is one, for checks that a Rust test cannot make. Exit status: 0 when all of them pass.
set -euo pipefail
task=$1 project=$2 out=${3:-/dev/stdout}
eval_dir=$(cd "$(dirname "$0")" && pwd)
src=$eval_dir/acceptance/$task.rs
[[ -f $src ]] || { echo "no acceptance tests for task '$task'" >&2; exit 2; }
export PATH=$HOME/.cargo/bin:$PATH
cat "$eval_dir/acceptance/support.rs" "$src" >"$project/tests/acceptance.rs"
cd "$project"
status=0
cargo test --offline --test acceptance >"$out" 2>&1 || status=$?
if [[ -f $eval_dir/acceptance/$task.sh ]]; then
    "$eval_dir/acceptance/$task.sh" "$project" >>"$out" 2>&1 || status=$?
fi
exit $status
