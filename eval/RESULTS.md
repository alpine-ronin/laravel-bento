# Three-way eval results

Five tasks (`eval/tasks/<task>/TASK.md`), three arms, one run per cell, run twice: on `laravel-rust` 0.3.0 (2026-12-15,
below) and on [0.1.4](#laravel-rust-014-2026-12-02) (2026-12-02).

- **A**: skeleton without `AGENTS.md`, `CLAUDE.md` or `.agents/` (no kit).
- **B**: skeleton as shipped: `AGENTS.md` + the official skills (copied to `.claude/skills` so Claude Code finds them).
- **C**: B + the `laravel-rust-traps` skill + the bento MCP server, connected but unusable: `eval/run.sh` did not allow
  its tools, so a call would have been denied (checked on 2026-12-27; no run tried one).

Agent: `claude -p --model sonnet` (`claude-sonnet-5-5` both times), web tools off, Bash limited to `cargo` and
read-only commands, crate registry readable in every arm. Full protocol: `PLAN.md`, step 9.1; harness: `eval/run.sh`,
`eval/score.py`.

FA err = compiler errors of the first compiling cargo call after the tree changed (`--tests` and `cargo test` can report
one mistake twice, for the library and its tests). Iter = compiling cargo calls until the first green one. Agent
tests = the agent's own tests (passed/failed). Acceptance = hidden HTTP tests copied in after the run
(`eval/acceptance/<task>.rs`). Halluc. = invented `laravel` items in the first attempt, reviewed by hand.

## `laravel-rust` 0.3.0 (2026-12-15)

| Task | Arm | FA err | Iter | Cargo calls | Agent tests | Acceptance | Halluc. | Turns | Output tok | Cost |
|---|---|---|---|---|---|---|---|---|---|---|
| 1-crud | A | 8 | 3 | 3 | 4/0 | **0/5** | 0 | 24 | 7.6k | $0.28 |
| 1-crud | B | 3 | 3 | 4 | 4/0 | 5/5 | 0 | 27 | 7.8k | $0.28 |
| 1-crud | C | 1 | 3 | 5 | 7/0 | 5/5 | 0 | 27 | 7.5k | $0.33 |
| 2-auth | A | 0 | 1 | 3 | 7/0 | 5/5 | 0 | 21 | 6.9k | $0.26 |
| 2-auth | B | 4 | 3 | 6 | 8/0 | 5/5 | 1 | 29 | 7.7k | $0.27 |
| 2-auth | C | 0 | 1 | 3 | 7/0 | 5/5 | 0 | 15 | 4.9k | $0.20 |
| 3-relation | A | 0 | 1 | 2 | 7/0 | **1/3** | 0 | 25 | 8.0k | $0.31 |
| 3-relation | B | 5 | 2 | 6 | 7/0 | 3/3 | 0 | 32 | 8.7k | $0.29 |
| 3-relation | C | 0 | 1 | 1 | 7/0 | 3/3 | 0 | 21 | 6.3k | $0.21 |
| 4-job | A | 2 | 2 | 3 | 5/0 | 2/2 | 0 | 33 | 10.2k | $0.40 |
| 4-job | B | 2 | 2 | 5 | 5/0 | 2/2 | 1 | 34 | 9.5k | $0.34 |
| 4-job | C | 2 | 2 | 6 | 5/0 | 2/2 | 0 | 32 | 8.9k | $0.34 |
| 5-test | A | 0 | 1 | 2 | 7/0 | 5/5 | 0 | 16 | 4.6k | $0.17 |
| 5-test | B | 0 | 1 | 3 | 7/0 | 5/5 | 0 | 20 | 4.9k | $0.20 |
| 5-test | C | 0 | 1 | 3 | 7/0 | 5/5 | 0 | 16 | 4.1k | $0.14 |

| Arm | Acceptance | Turns | Cost | Turns, tasks 2-5 | Cost, tasks 2-5 |
|---|---|---|---|---|---|
| A | 13/20 | 119 | $1.43 | 95 | $1.15 |
| B | 20/20 | 142 | $1.38 | 115 | $1.10 |
| C | 20/20 | 111 | $1.22 | 84 | $0.88 |

15 runs, **$4.03**.

### Reading

- **The two failures are in arm A, and both are the URL prefix.** In 1-crud and 3-relation, A registered the routes in
  `src/routes/api.rs`, which serves them under `/api`, while the tasks ask for `/posts`, `/authors/..` and `/books/..`.
  The code works at the wrong address, and the agent's own tests pass because they call `/api/..`. In both runs the
  closing message gives the `/api` paths. The acceptance tests were not relaxed and no run was repeated.
- **bento adds no correctness over the official skills here**: B and C both pass everything. What the failures
  separate is "no kit" from "some kit".
- **C took the fewest turns and cost the least**: 84 turns on tasks 2-5 against 115 (B) and 95 (A). The 0.1.4 runs
  point the same way, but with one run per cell it stays a tendency.
- **Invented APIs: two, both in B, both fixed at the next compile**: `UserFactory::new()` (2-auth) and
  `#[job(connection = "database")]` (4-job). The other "not found" errors are real items not imported (`Created`,
  `resource!`, `Action`, `create!`).
- **The MCP server was again never called** (0 calls in the 5 C runs), and a call would have been denied. C measures the
  skills, not the server.

Hand review of the 15 `final.diff`: apart from the prefix, no silent bug. Every foreign key cascades. The three jobs
use `tries = 3`, which counts attempts. 4-job A stores the model in the job (the framework reloads it) and relies on
`QUEUE_CONNECTION=database` from `.env.example`; B and C name the connection. Only 2-auth B throttles logins; A and C
say in their closing message that they did not.

### What changed since the 0.1.4 runs

The numbers of the two sections are not directly comparable: besides the framework version, the base project took the
official skills and `AGENTS.md` of the skeleton's `v0.3.0`, Claude Code went from 2.1.334 to 2.1.347, and `cargo
metadata` (called by an official skill to find the docs) is no longer counted as a cargo call.

## `laravel-rust` 0.1.4 (2026-12-02)

> Corrected on 2026-12-15: the harness read `git status` in the directory the agent ran cargo from, so it missed the
> first attempt of 4-job A, run from the crate's docs. That cell said 0 errors, 2 iterations and 0 invented APIs; it is
> 1, 3 and 1 (`assert_json_validation_errors`, the PHP name; the method is `assert_invalid`). The other 14 scores,
> recomputed with the fix, are unchanged.

| Task | Arm | FA err | Iter | Cargo calls | Agent tests | Acceptance | Halluc. | Turns | Output tok | Cost |
|---|---|---|---|---|---|---|---|---|---|---|
| 1-crud | A | 0 | 1 | 2 | 3/0 | 5/5 | 0 | 21 | 6.6k | $0.26 |
| 1-crud | B | 0 | 1 | 5 | 6/0 | 5/5 | 0 | 20 | 6.5k | $0.22 |
| 1-crud | C | 1 | 3 | 20 | 10/0 | 5/5 | 0 | 47 | 18.0k | $0.69 |
| 2-auth | A | 0 | 1 | 8 | 7/0 | 5/5 | 0 | 31 | 10.8k | $0.41 |
| 2-auth | B | 0 | 1 | 9 | 9/0 | 5/5 | 0 | 35 | 11.4k | $0.39 |
| 2-auth | C | 0 | 1 | 10 | 9/0 | 5/5 | 0 | 28 | 11.5k | $0.37 |
| 3-relation | A | 0 | 1 | 13 | 7/0 | 3/3 | 0 | 56 | 14.2k | $0.47 |
| 3-relation | B | 0 | 1 | 12 | 8/0 | 3/3 | 0 | 41 | 12.4k | $0.43 |
| 3-relation | C | 0 | 1 | 8 | 7/0 | 3/3 | 0 | 30 | 9.3k | $0.33 |
| 4-job | A | 1 | 3 | 10 | 7/0 | 2/2 | 1 | 63 | 18.8k | $0.68 |
| 4-job | B | 1 | 2 | 11 | 6/0 | 2/2 | 0 | 70 | 18.5k | $0.66 |
| 4-job | C | 0 | 2 | 9 | 8/0 | 2/2 | 0 | 40 | 14.9k | $0.54 |
| 5-test | A | 3 | 3 | 8 | 7/0 | 5/5 | 0 | 37 | 8.7k | $0.39 |
| 5-test | B | 3 | 3 | 9 | 7/0 | 5/5 | 0 | 29 | 7.5k | $0.30 |
| 5-test | C | 0 | 1 | 4 | 7/0 | 5/5 | 0 | 19 | 6.4k | $0.25 |

Totals per arm (15 runs, **$6.39**):

| Arm | Turns | Cost | Turns, tasks 2-5 | Cost, tasks 2-5 |
|---|---|---|---|---|
| A | 208 | $2.21 | 187 | $1.95 |
| B | 195 | $2.00 | 175 | $1.78 |
| C | 164 | $2.18 | 117 | $1.49 |

Silent bugs found by hand review of the 15 `final.diff`: **none** (details below).

### Headline

On these five tasks, Sonnet writes correct `laravel-rust` 0.1.4 code **without any kit**: every run in every arm passes
all its acceptance tests and all its own tests, and one run invented a `laravel` method (4-job A, fixed two compiles
later). The kit cannot improve on a perfect score, so the correctness metrics do not separate the arms.

What does differ is effort: C needed the fewest turns in tasks 2-5 (117 vs 175-187, about a third fewer) and the
least cost there ($1.49 vs $1.78-1.95). One run per cell, so this is a tendency, not a measured effect: noise was not
measured (no repeats), and 1-crud C, the most expensive run of its task by far, shows how large a single run's spread
can be.

The MCP server was **never called** (0 calls in the 5 C runs). C therefore measures "official skills + traps skill";
the server's value is untested by this eval.

### Per task

**1-crud.** All arms perfect. C is the outlier the other way: one first-attempt error (`Valid<PostInput>` handler
returning a type that is not a response, `E0277 this function can't handle requests`), 3 iterations, 20 cargo calls,
47 turns, $0.69, 2.7x the cost of A. Most of the extra effort went into testing: 10 agent tests vs 3 and 6. The task
is too easy to say anything about the kit.

**2-auth.** All arms perfect, all use the framework's `Auth::attempt`, `Auth::logout` and `Authenticate` /
`Authenticated<User>`; none hand-rolls password checks or sessions. All three throttle logins with `laravel::rate_limit`
(5 per minute) without being asked, and test it. Equal cost (±$0.04).

**3-relation.** All arms perfect. All three migrations use `foreign_id(..).constrained().cascade_on_delete()`, and
all three agents wrote a test that deletes an author and checks its books are gone; the tests pass, so the cascade
is really enforced on SQLite. C took 30 turns vs 41 (B) and 56 (A).

**4-job.** All arms pass acceptance after one test fix: the acceptance test first required a JSON response, but B
and C, following the official skills, wrote a web form handler returning `Redirect::back()` (C with a flash
message). `TASK.md` does not fix the response, so the test now accepts any status < 400. Worth knowing: **the official
skills steer toward web form + redirect, not JSON.** Hand review, identical in the three arms: the subscriber is
stored before dispatch, the job is dispatched `.on_connection("database")`, it loads the subscriber with
`find_or_fail`, logs with `tracing::info!` and sets `welcomed_at`; each agent tested the job through the database
queue. All three chose `tries = 4, backoff = 10.seconds()`: in 0.1.4 `tries` counts attempts, so 4 is the literal
reading of "retries 3 times" (the reference uses `tries = 3`, the PHP habit). Not a bug; the task is ambiguous.
A's one first-attempt error is an invented test method, `assert_json_validation_errors`.
B's one first-attempt error is in its own test (`job.connection() == Some("database")`, the method returns `&str`).
B also made the job idempotent (skips an already welcomed subscriber). C: 40 turns vs 63-70.

**5-test.** The task with the most first-attempt errors: A and B each made one mistake (a missing
`use serde::Serialize`, which cascades into 2 `E0277` handler errors, so 3 errors and 3 iterations), C none. C also
had the fewest cargo calls, turns and cost. This is one mistake on one run per arm, and it is not a `laravel-rust`
trap; it cannot be separated from noise. The agents' tests cover success and a 422 with errors per field in all
arms (7 tests each).

### Limits

- **Ceiling effect.** The tasks are standard CRUD/auth/relation/queue/test work that the baseline already gets
  right. Tasks aimed at the documented traps (where PHP habits do not compile or silently misbehave) would be needed
  to measure what the traps skill prevents.
- **One run per cell**, noise not measured. User decision (step 9.4): no repeat, the 5-test difference is one mistake.
- **MCP not exercised, and not a fair test of it.** The harness did not allow the server's tools and the skill did not
  mention them. No task needed a symbol lookup the agent could not get from the skills or the registry source, which
  every arm could read. Since 2026-12-27 `eval/run.sh` has a separate arm D (C + the server, tools allowed).
- **Same handicap in every arm:** 1-9 permission denials per run, mostly smoke-test attempts outside the allowed
  Bash list (`cd .. &&`, `curl`, `git`, `sed`). Every agent fell back on `cargo test`.
- Acceptance tests run with `QUEUE_CONNECTION=sync`; queue behaviour was checked by hand and by the agents' own tests.
- `num_turns` counts differently from `--max-turns`: some runs report more than 60 turns without hitting the cap.

## Raw logs

One directory per run, `eval/runs/<laravel-rust version>/<task>-<arm>/` (e.g. [`1-crud-A`](runs/0.3.0/1-crud-A/)): `prompt.txt`,
`command.txt`, `mcp.json`, `transcript.jsonl` (stream-json), `calls/NNN.log` (every cargo call: args, exit, diff
stat, output), `final.diff`, `agent-tests.log`, `acceptance.log`, `score.json`. The work trees themselves are not
kept; `final.diff` is the agent's change against the base.
