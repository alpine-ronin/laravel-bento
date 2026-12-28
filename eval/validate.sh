#!/usr/bin/env bash
# Validate the acceptance tests: each suite must pass on its reference solution, fail on the bare base, and fail on
# each mutant (eval/mutants/<task>/<trap>.patch: the reference with one trap's mistake put in) at the check that the
# patch's first line names. A task with a starting app (eval/start/<task>, laid over the base) must also start green:
# the app compiles and its own tests pass.
# Usage: eval/validate.sh [task ...]   (default: every task with a reference)
#   EVAL_SLOT=<name>: separate work and target directories, to validate several tasks at once.
set -uo pipefail
eval_dir=$(cd "$(dirname "$0")" && pwd)
slot=validate${EVAL_SLOT:+-$EVAL_SLOT}
work=$eval_dir/.work/$slot
export PATH=$HOME/.cargo/bin:$PATH
export CARGO_TARGET_DIR=$eval_dir/.target/$slot CARGO_BUILD_BUILD_DIR=$eval_dir/.target/$slot/build
tasks=("$@")
[[ ${#tasks[@]} -gt 0 ]] || tasks=($(ls "$eval_dir/reference"))
status=0
for task in "${tasks[@]}"; do
    variants=(reference bare)
    for patch in "$eval_dir/mutants/$task"/*.patch; do
        [[ -f $patch ]] && variants+=("$(basename "$patch" .patch)")
    done
    for variant in "${variants[@]}"; do
        dir=$work/project
        rm -rf "$dir" && mkdir -p "$dir"
        cp -r "$eval_dir/base/." "$dir/"
        [[ ! -d $eval_dir/start/$task ]] || cp -r "$eval_dir/start/$task/." "$dir/"
        cp "$dir/.env.example" "$dir/.env"
        [[ $variant == bare ]] || cp -r "$eval_dir/reference/$task/." "$dir/"
        log=$work/$task-$variant.log
        expected=fail check=
        case $variant in
            reference) expected=pass ;;
            bare)
                if [[ -d $eval_dir/start/$task ]] && ! (cd "$dir" && cargo test --offline) >"$work/$task-start.log" 2>&1; then
                    echo "FAIL $task: the starting app's own tests fail (log: $work/$task-start.log)"
                    status=1
                fi
                ;;
            *)
                patch=$eval_dir/mutants/$task/$variant.patch
                check=$(sed -n '1s/^fails: //p' "$patch")
                patch -s -d "$dir" -p1 <"$patch" || { echo "FAIL $task on $variant: the patch does not apply"; status=1; continue; }
                ;;
        esac
        if "$eval_dir/acceptance.sh" "$task" "$dir" "$log"; then result=pass; else result=fail; fi
        summary=$(grep -E '^test result:|^error(\[|:)' "$log" | head -n 3 | tr '\n' ' ')
        # A mutant that does not compile proves nothing: its check must have run and failed.
        if [[ $result == "$expected" ]] && { [[ -z $check ]] || grep -q "^test $check \.\.\. FAILED" "$log"; }; then
            echo "ok   $task on $variant: $result  $summary"
        else
            echo "FAIL $task on $variant: $result, expected $expected${check:+ at $check}  $summary (log: $log)"
            status=1
        fi
    done
done
exit $status
