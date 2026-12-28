#!/usr/bin/env python3
"""Score one eval run directory (eval/runs/<version>/<task>-<arm>[-<n>]/) and write score.json.

Metrics (protocol in PLAN.md step 9.1):
- first_attempt: the first logged compiling cargo call (check/build/test/run/clippy, so not fmt) made after the tree
  differs from the base; first_attempt_errors: its count of compiler errors.
- iterations_to_compile: compiling cargo calls from the first attempt up to and including the first that compiles
  (null if none did).
- hallucination_candidates: distinct "not found" errors of the first attempt (unresolved imports, unknown items,
  methods, fields, macros, attributes); reviewed by hand before counting as hallucinated APIs.
- agent_tests / acceptance: passed and failed counts from the final `cargo test` and the hidden acceptance suite.
- turns, tokens, cost, permission_denials: from the stream-json result line of the transcript;
  mcp_calls: bento MCP tool calls per tool.
"""
import json
import re
import sys
from pathlib import Path

COMPILING = {"check", "build", "test", "run", "clippy"}
ERROR = re.compile(r"^error(\[E\d{4}\])?: (?!could not compile|aborting due to|test failed|\d+ previous error)", re.M)
NOT_FOUND = re.compile(
    r"^error\[(E0432|E0433|E0412|E0425|E0599|E0609|E0560|E0422|E0405|E0407|E0574)\]: (.*)$"
    r"|^error: (cannot find (?:macro|attribute|derive macro) .*)$",
    re.M,
)
RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed", re.M)


def parse_call(path):
    text = path.read_text(errors="replace")
    head, _, output = text.partition("\n--- output\n")
    header, _, rest = head.partition("--- status\n")
    fields = dict(line.split(": ", 1) for line in header.splitlines() if ": " in line)
    status = rest.partition("--- diff")[0].strip()
    args = fields.get("args", "").split()
    sub = next((a for a in args if not a.startswith("-") and not a.startswith("+")), "")
    return {
        "file": path.name,
        "args": fields.get("args", ""),
        "subcommand": sub,
        "exit": int(fields.get("exit", "-1")),
        # The base compiles: errors mean a changed tree, even when the status was read from another directory.
        "dirty": bool(status) or bool(ERROR.search(output)),
        "errors": len(ERROR.findall(output)),
        # `--quiet` prints no "Finished"; a failing test run has it but exits non-zero.
        "compiled": sub in COMPILING and (fields.get("exit") == "0" or "Finished " in output)
        and not ERROR.search(output),
        "output": output,
    }


def test_counts(path):
    if not path.exists():
        return None
    text = path.read_text(errors="replace")
    results = RESULT.findall(text)
    if not results:
        return {"passed": 0, "failed": None, "compiled": False}
    return {"passed": sum(int(p) for p, _ in results), "failed": sum(int(f) for _, f in results), "compiled": True}


def transcript_result(path):
    result = None
    if path.exists():
        for line in path.read_text(errors="replace").splitlines():
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            if event.get("type") == "result":
                result = event
    if not result:
        return {}
    mcp = {}
    for line in path.read_text(errors="replace").splitlines():
        for name in re.findall(r'"name":"mcp__bento__(\w+)"', line):
            mcp[name] = mcp.get(name, 0) + 1
    usage = result.get("usage", {})
    return {
        "turns": result.get("num_turns"),
        "cost_usd": result.get("total_cost_usd"),
        "input_tokens": usage.get("input_tokens"),
        "cache_read_tokens": usage.get("cache_read_input_tokens"),
        "cache_creation_tokens": usage.get("cache_creation_input_tokens"),
        "output_tokens": usage.get("output_tokens"),
        "is_error": result.get("is_error"),
        "subtype": result.get("subtype"),
        "permission_denials": len(result.get("permission_denials") or []),
        "mcp_calls": mcp,
    }


def score(run):
    all_calls = [parse_call(p) for p in sorted((run / "calls").glob("*.log"))]
    calls = [c for c in all_calls if c["subcommand"] in COMPILING]
    first = next((i for i, c in enumerate(calls) if c["dirty"]), None)
    out = {"run": run.name, "cargo_calls": len(all_calls)}
    if first is None:
        out.update(first_attempt=None, first_attempt_errors=None, iterations_to_compile=None,
                   hallucination_candidates=[])
    else:
        attempt = calls[first]
        compiled = next((i for i in range(first, len(calls)) if calls[i]["compiled"]), None)
        candidates = sorted({m.group(2) or m.group(3) for m in NOT_FOUND.finditer(attempt["output"])})
        out.update(
            first_attempt=f'{attempt["file"]} (cargo {attempt["args"]})',
            first_attempt_errors=attempt["errors"],
            iterations_to_compile=None if compiled is None else compiled - first + 1,
            hallucination_candidates=candidates,
        )
    out["agent_tests"] = test_counts(run / "agent-tests.log")
    out["acceptance"] = test_counts(run / "acceptance.log")
    out.update(transcript_result(run / "transcript.jsonl"))
    return out


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: score.py <run-dir>")
    run = Path(sys.argv[1])
    result = score(run)
    (run / "score.json").write_text(json.dumps(result, indent=2) + "\n")
    acc = result["acceptance"] or {}
    print(f'{result["run"]}: first-attempt errors {result["first_attempt_errors"]}, '
          f'iterations to compile {result["iterations_to_compile"]}, '
          f'acceptance {acc.get("passed")} passed / {acc.get("failed")} failed, '
          f'turns {result.get("turns")}, cost {result.get("cost_usd")}')


if __name__ == "__main__":
    main()
