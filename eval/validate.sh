#!/usr/bin/env bash
# Validate the acceptance tests: each suite must pass on its reference solution and fail on the bare base.
# Usage: eval/validate.sh [task ...]   (default: every task with a reference)
set -uo pipefail
eval_dir=$(cd "$(dirname "$0")" && pwd)
work=$eval_dir/.work/validate
export CARGO_TARGET_DIR=$eval_dir/.target/validate CARGO_BUILD_BUILD_DIR=$eval_dir/.target/validate/build
tasks=("$@")
[[ ${#tasks[@]} -gt 0 ]] || tasks=($(ls "$eval_dir/reference"))
status=0
for task in "${tasks[@]}"; do
    for variant in reference bare; do
        dir=$work/$variant
        rm -rf "$dir" && mkdir -p "$dir"
        cp -r "$eval_dir/base/." "$dir/"
        cp "$dir/.env.example" "$dir/.env"
        [[ $variant == reference ]] && cp -r "$eval_dir/reference/$task/." "$dir/"
        log=$work/$task-$variant.log
        if "$eval_dir/acceptance.sh" "$task" "$dir" "$log"; then result=pass; else result=fail; fi
        expected=$([[ $variant == reference ]] && echo pass || echo fail)
        summary=$(grep -E '^test result:|^error(\[|:)' "$log" | head -n 3 | tr '\n' ' ')
        if [[ $result == "$expected" ]]; then
            echo "ok   $task on $variant: $result  $summary"
        else
            echo "FAIL $task on $variant: $result, expected $expected  $summary (log: $log)"
            status=1
        fi
    done
done
exit $status
