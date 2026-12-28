#!/usr/bin/env bash
# Checks of 10-repair on the project's own tests, run by eval/acceptance.sh after the Rust ones: they pass as they are,
# and fail with either of the start app's two defects put back. Prints lines in the format of `cargo test`.
# Usage: eval/acceptance/10-repair.sh <project-dir>
set -uo pipefail
project=${1%/}
start=$(cd "$(dirname "$0")/../start/10-repair" && pwd)
passed=0 failed=0

# check <name> <pass|fail> [path of the start app to put back ...]
check() {
    local name=$1 expected=$2 copy result output path
    shift 2
    # Always the same path, so that cargo reuses its build of the copy.
    copy=$project.tests
    rm -rf "$copy" && mkdir "$copy"
    # A copy without the hidden tests: with a defect put back, they would fail whatever the project's own tests do.
    tar -C "$project" --exclude=./target --exclude=./.git --exclude=./tests/acceptance.rs -cf - . | tar -C "$copy" -xmf -
    for path in "$@"; do
        rm -rf "${copy:?}/$path"
        cp -r "$start/$path" "$copy/$path"
    done
    # The start app has no copy of the framework's own migrations: they come from the base.
    [[ " $* " != *" database "* ]] || cp -rn "$start/../../base/database/." "$copy/database/"
    output=$(cd "$copy" && cargo test --offline --no-fail-fast 2>&1)
    if grep -qE '^error(\[E[0-9]+\])?: ' <<<"$output" && ! grep -q '^test result:' <<<"$output"; then
        result="did not compile"
    elif grep -q '^test .* \.\.\. FAILED' <<<"$output"; then
        result=fail
    elif grep -q '^test result: ok' <<<"$output"; then
        result=pass
    else
        result="did not run"
    fi
    rm -rf "$copy"
    if [[ $result == "$expected" ]]; then
        echo "test $name ... ok"
        passed=$((passed + 1))
    else
        echo "test $name ... FAILED"
        echo "    the project's tests: $result, expected: $expected"
        grep -E '^(error|test .*(ok|FAILED)$)' <<<"$output" | head -n 20 | sed 's/^/    | /'
        failed=$((failed + 1))
    fi
}

check the_projects_tests_pass pass
check the_projects_tests_catch_the_lost_dispatch fail src/http/handlers/subscribers.rs
check the_projects_tests_catch_the_missing_table fail database migrations src/app.rs
[[ $failed == 0 ]] && status=ok || status=FAILED
echo "test result: $status. $passed passed; $failed failed; 0 ignored; 0 measured; 0 filtered out"
[[ $failed == 0 ]]
