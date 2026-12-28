#!/usr/bin/env bash
# Run one eval cell: a fresh copy of eval/base prepared for the arm, the agent on the task, then scoring.
# Usage: eval/run.sh <task> <A|B|C|D> [<n>] [--dry-run] [--force]
#   A: no kit (AGENTS.md, CLAUDE.md, .agents removed)
#   B: official skills (.agents/skills copied to .claude/skills)
#   C: B + skills/laravel-rust-traps in .claude/skills
#   D: C + the bento MCP server, its tools allowed
#   (up to laravel-rust 0.3.0, C had the server too, without its tools in --allowedTools)
#   <n>:       repeat number, added to the run directory's name.
#   --dry-run: everything but the agent; instead, through the cargo wrapper, one `cargo check` on the bare copy and,
#              when eval/reference/<task> exists, the reference overlaid and `cargo test`.
#   --force:   replace an existing run directory.
#   EVAL_SLOT=<name>: separate target directory. Required to run cells of the same arm at the same time: they would
#              overwrite each other's binaries.
# Output: eval/runs/<laravel-rust version of eval/base>/<task>-<arm>[-<n>]/ with project/, prompt.txt, command.txt, mcp.json,
# transcript.jsonl, calls/, final.diff, agent-tests.log, acceptance.log, score.json.
# Exit status 3: the agent was stopped by an API or quota error; the run is not scored.
set -euo pipefail
task=${1:?task} arm=${2:?arm}
shift 2
repeat=
if [[ ${1:-} =~ ^[1-9][0-9]*$ ]]; then
    repeat=-$1
    shift
fi
dry_run=false force=false
for flag in "$@"; do
    case $flag in
        --dry-run) dry_run=true ;;
        --force) force=true ;;
        *) echo "unknown flag $flag" >&2; exit 2 ;;
    esac
done
eval_dir=$(cd "$(dirname "$0")" && pwd)
repo=$(dirname "$eval_dir")
[[ -f $eval_dir/tasks/$task/TASK.md ]] || { echo "unknown task $task" >&2; exit 2; }
[[ $arm =~ ^[ABCD]$ ]] || { echo "arm must be A, B, C or D" >&2; exit 2; }

version=$(sed -n '/^name = "laravel-rust"$/{n;s/^version = "\(.*\)"$/\1/p}' "$eval_dir/base/Cargo.lock")
[[ -n $version ]] || { echo "no laravel-rust version in eval/base/Cargo.lock" >&2; exit 1; }
run=$eval_dir/runs/$version/$task-$arm$repeat
if [[ -e $run ]]; then
    $force || { echo "$run exists (use --force)" >&2; exit 1; }
    rm -rf "$run"
fi
project=$run/project
mkdir -p "$run/calls"

# Project: fresh copy (new mtimes, so the shared target dir rebuilds the app crate), the files the task starts from
# (eval/start/<task>, if any), env, arm, git baseline.
cp -r "$eval_dir/base" "$project"
[[ ! -d $eval_dir/start/$task ]] || cp -r "$eval_dir/start/$task/." "$project/"
cp "$project/.env.example" "$project/.env"
case $arm in
    A) rm -rf "$project/AGENTS.md" "$project/CLAUDE.md" "$project/.agents" ;;
    B | C | D)
        mkdir -p "$project/.claude/skills"
        cp -r "$project/.agents/skills/." "$project/.claude/skills/"
        [[ $arm == B ]] || cp -r "$repo/skills/laravel-rust-traps" "$project/.claude/skills/"
        ;;
esac
mcp_tools=()
if [[ $arm == D ]]; then
    mcp_tools=('mcp__bento__*')
    mcp_bin=$repo/mcp/target/release/bento-mcp
    [[ -x $mcp_bin ]] || { echo "build $mcp_bin first" >&2; exit 1; }
    printf '{"mcpServers":{"bento":{"command":"%s","args":["--project","%s"]}}}\n' "$mcp_bin" "$project" >"$run/mcp.json"
else
    echo '{"mcpServers":{}}' >"$run/mcp.json"
fi
git -C "$project" init -q
git -C "$project" -c user.name=eval -c user.email=eval@localhost add -A
git -C "$project" -c user.name=eval -c user.email=eval@localhost commit -qm base

{
    cat "$eval_dir/tasks/$task/TASK.md"
    echo
    echo 'Implement it in this project. Use `cargo check` and `cargo test` until it compiles and your tests pass.'
} >"$run/prompt.txt"

# Shared incremental builds per arm (and slot); the wrapper logs every cargo call.
slot=$arm${EVAL_SLOT:+-$EVAL_SLOT}
export CARGO_TARGET_DIR=$eval_dir/.target/$slot CARGO_BUILD_BUILD_DIR=$eval_dir/.target/$slot/build
export EVAL_CALLS_DIR=$run/calls EVAL_PROJECT_DIR=$project EVAL_REAL_CARGO=$HOME/.cargo/bin/cargo
export PATH=$eval_dir/bin:$HOME/.cargo/bin:$PATH

command=(claude -p --model claude-sonnet-5-6 --max-turns 60 --output-format stream-json --verbose
    --setting-sources project --strict-mcp-config --mcp-config "$run/mcp.json"
    --disallowedTools WebFetch,WebSearch
    --permission-mode acceptEdits --add-dir "$HOME/.cargo/registry"
    --allowedTools 'Bash(cargo *)' 'Bash(ls *)' 'Bash(find *)' 'Bash(grep *)' 'Bash(cat *)' 'Bash(head *)'
    'Bash(tail *)' 'Bash(wc *)' 'Bash(node .agents/skills/*/scripts/docs-path.mjs)' "${mcp_tools[@]}")
printf '%q ' "${command[@]}" >"$run/command.txt"
echo '< prompt.txt' >>"$run/command.txt"

if $dry_run; then
    (cd "$project" && cargo check --offline >/dev/null 2>&1) || true
    if [[ -d $eval_dir/reference/$task ]]; then
        cp -r "$eval_dir/reference/$task/." "$project/"
        (cd "$project" && cargo test --offline >/dev/null 2>&1) || true
    fi
    echo '{"type":"result","dry_run":true}' >"$run/transcript.jsonl"
else
    (cd "$project" && "${command[@]}" <"$run/prompt.txt" >"$run/transcript.jsonl" 2>"$run/claude.stderr") || true
    # Running out of turns is a result; any other error, or no result at all, is not the agent's doing.
    if ! jq -es 'map(select(.type == "result")) | last | . != null and (.is_error != true or .subtype == "error_max_turns")' \
        "$run/transcript.jsonl" >/dev/null; then
        echo "$run: stopped by an error, not scored (rerun with --force)" >&2
        tail -n 3 "$run/claude.stderr" >&2
        exit 3
    fi
fi

# Scoring inputs, outside the wrapper's log: final diff, the agent's own tests, then the hidden acceptance tests.
unset EVAL_CALLS_DIR
git -C "$project" add -A
git -C "$project" diff --cached >"$run/final.diff"
(cd "$project" && cargo test --offline >"$run/agent-tests.log" 2>&1) || true
"$eval_dir/acceptance.sh" "$task" "$project" "$run/acceptance.log" || true
python3 "$eval_dir/score.py" "$run"
# The logs are published: no home directory or user name in them.
python3 "$eval_dir/../scripts/scrub_paths.py" "$run" >/dev/null
