# ADR 1248: F-1243 registration: the intermittent failures of test_gate_selection_f1186 d1b and analysis_setup_f1123 t3

Status: **REGISTERED 2026-12-20, written before any code of F-1243 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1243-intermittent-d1b-t3.md` ([the brief](briefs/f1243-intermittent-d1b-t3.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1243-intermittent-d1b-t3`, on main at 4d11a634c. Item: F-1243. Scratch folder
`E:/projects/cfd/w49i-work/f1243-intermittent-d1b-t3-scratch`.

Size (agent): done; 0; 1; 1; 90000

## What was read (no check was run)

AGENTS.md, the rules and the brief in full; F-1243 in `docs/roadmap.json`; `scripts/test_gate_selection_f1186.py`
lines 1 to 120 and 270 to 480; the `run:` blocks of the gate job of `.github/workflows/gate.yml` that pipe one command
into another; the job `scripts` of `.github/workflows/ci.yml` and the head of `.github/workflows/pr-check.yml`;
`crates/rcfd-api/tests/analysis_setup_f1123.rs` in full and its `analysis_setup_f1123.mutation.patch`; ADR 1234, its
rows R3, A3, F3 and G and their results; the log of the first attempt of run 50295037059
(`gh run view 50295037059 --attempt 1 --log-failed`); the log of shard 1 of run 49988511271;
`E:/projects/cfd/w49i-work/push-batch10c.log` lines 12240 to 12312 and 13167 to 13185.

## d1b: what the log says and the cause proposed

Run 50295037059 is the workflow CI on pull request 44; the failing job is `scripts` ("gate and release script
self-tests"), on ubuntu-24.04, which checks out the merge ref with `fetch-depth: 0` (ADR 1235) and runs
`python -m unittest discover -s scripts`. The failure is at `test_gate_selection_f1186.py:463`, for
`('schedule', 4, 4)`, in element 3 of the plan (the step `fmt`): the head render recorded
`python -c import json,sys; ...` first where the expected render recorded `cargo metadata --no-deps ...` first. The
two lists have the same length (3731 characters follow in both): the lines are the same two, in the other order.

The step `fmt` of `gate.yml` (lines 225 and 226) is the one place in the gate job where one recorded command is piped
into another:

    pkgs=$(cargo metadata --no-deps --format-version 1 --locked |
           python -c "import json,sys; ...")

The test replaces `cargo` and `python` by shell functions that each append one line to the file `$PLAN`
(`PRELUDE`, `test_gate_selection_f1186.py:313` to `:318`). Bash starts both members of a pipeline at once, each in its
own subshell; the stand-in for `python` does not read its input, so nothing orders the two appends. Which line is
first is decided by the scheduler. d1b renders the workflow 18 times (9 contexts, head and expected); it fails when
one render of a pair has the order turned. This is the cause proposed. It is not the checkout (the job has the whole
history and the base commit was read: the comparison ran), not a fallback command (there is none: both lines are in
both renders) and not a timeout.

Fix planned, in the test's stand-ins only: the stand-in for `python` reads its input to the end when its input is a
pipe, as the real command of that step does (`json.load(sys.stdin)`), and `bash_step` starts bash with an empty input
so that only a member of a pipeline has a pipe as its input. The upstream member's line is then written before the
downstream member's, in every run. The assertion of d1b and its expected plan are not changed.

## t3: what the logs say

1. The hosted run 49988511271 ran on e17757d3e (2026-12-17 06:02 UTC). The fix of ADR 1234, d67838d7e (11:07 UTC the
   same day), is not an ancestor of that commit (`git merge-base --is-ancestor`). The failure of that run is the one ADR
   1234 diagnosed (every process of the binary removed and rebuilt the one folder `f1123/proj`; R3 177 of 400 failed)
   and removed (the folder is named by the process id).
2. The failure in `push-batch10c.log` at line 12262 is not a failure of the test. The binary ran from
   `target/mutation` with one test selected, after the push script applied the committed mutation
   `analysis_setup_f1123.mutation.patch` (MU1 of ADR 1079: mode `coupled` no longer needs a solid case); the miss
   printed is that mutation's (`e01: SU130 ... solid.case: MISSED`), and line 13167 of the same log records it:
   "mutation crates/rcfd-api/tests/analysis_setup_f1123.mutation.patch: ... failed as expected". The next block of the
   log is the mutation of `feature_registry_f1108`, failing in the same way. The push ended with exit 0.

So no failure of t3 is known on a commit that holds d67838d7e. What the earlier fix left: one folder of about 170 kB
per test process under `target/tmp/f1123`, removed only when a later process has the same id. Two processes alive at
once never share an id, so the folder is not shared. No change of the test is planned; the rows below measure that.

## Checks

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| D0 | the pipeline alone, before the fix: `x=$(cargo a \| python b)` under the unchanged `PRELUDE` and `GATE_STUBS`, 500 times; plans whose first line is `python b` are counted | a search: the count is recorded | the brief (a measured rate where it cannot be forced) | unknown | 1 | code verification |
| D1 | unchanged d1b, with the stand-in for `cargo` delayed by 0.3 s in the head renders only (a driver in the scratch folder replaces `render_gate`; no file of the repository is edited), 5 runs | 5 of 5 fail, each at `:463` with the two lines of the step `fmt` in the other order | the brief (a condition under which it fails on demand); run 50295037059 | 5 of 5 | 1 | code verification |
| D2 | d1b after the fix under the condition of D1, 50 runs one after the other | 50 of 50 pass | F-1243's acceptance (at least 50) | 50 | 1 | code verification |
| D3 | new test `scripts/test_gate_render_order_f1243.py`: a pipeline of two recorded commands with the upstream one delayed is recorded in pipeline order; and the committed mutation `scripts/test_gate_render_order_f1243.mutation.patch` (the fix taken out) | passes; fails with the mutation | rule 16 | as limited | 1 | code verification |
| D4 | the checkout as the job `scripts` of `ci.yml` makes it for a pull request: a merge commit of the final head with a commit beside it (as `gh pr update-branch` and the merge ref add), fetched whole from a bare copy in the scratch folder and checked out detached; `python -m unittest scripts/test_gate_selection_f1186.py` | no failure and no error; d1b ran | F-1243's acceptance (the checkout as the pull-request check makes it) | passes | 1 | code verification |
| D5 | the same merge commit fetched with `--depth 2` (the depth of the job `plan` of `pr-check.yml`, which does not run this file) | a record: what d1b does | F-1243's acceptance ("shallow") | an error in `setUpClass` (`git show 3fd054ea0`: the commit is absent), the defect ADR 1235 removed from the job by `fetch-depth: 0` | 1 | code verification |
| D6 | `python -m unittest scripts/test_gate_selection_f1186.py` in the worktree after the fix | no failure and no error | rule 7 | passes | 1 | code verification |
| T1 | `analysis_setup_f1123` with line `:110` to `:112` as before d67838d7e (an edit that is not committed, restored after the build): its eight tests as eight processes started together, 50 rounds (400 processes) | at least 1 failed process | ADR 1234, R3 (177 of 400) | more than 50 | 1 | code verification |
| T2 | the binary of the head: the same eight together, 50 rounds (400 processes); then t3, t5 and t1 together as in run 49988511271, 50 rounds (150) | 0 failed of 400 and 0 of 150; t3 passes 100 times in a row | F-1243's acceptance (at least 50) | 0 | 1 | code verification |

Also run: `git apply --check` on every tracked `*.mutation.patch`; `python scripts/process_report.py --check`;
`python scripts/roadmap_proposals.py check`. The build of T1 and T2 uses `CARGO_BUILD_JOBS=2` and a target folder under
the scratch folder, after a look at the free memory. Not run: the workspace suite; a hosted gate, unless a Rust file
is changed in a commit (none is planned).

A row whose limit is not met is not re-run: a different cause is written as an amendment before any corrected run
(rule 2). If D0 counts 0, the cause still stands on D1 and D2 (the order is forced, not waited for).

## Negative controls and mutations (rule 16)

D1 is the run before the fix that the fix must turn. D3's mutation is committed. T1 is the run of the test as it was
before ADR 1234's fix. `analysis_setup_f1123.mutation.patch` and `test_gate_selection_f1186.mutation.patch` must still
apply.

## Edits of existing test files

Rule 2 forbids them; the brief allows one here where the fault is in the test, as its own commit, least in extent,
with every assertion kept, listed with old and new lines in the addendum for the maintainer. Planned: one,
`scripts/test_gate_selection_f1186.py` (the stand-in for `python` in `PRELUDE` and the input of bash in `bash_step`).
None of `analysis_setup_f1123.rs`.

## Decision rule

**Done** if D1 fails as limited, D2, D3, D4 and D6 meet their limits, T1 has a failure and T2 has none. **Partial**
if a limit is missed with a diagnosed cause, or if D5 shows a failure that the checkout of the job that runs the test
can meet. **Todo** if neither cause is confirmed. Reading "a shallow merge-ref checkout as the pull-request check
makes it" as the checkout of the job that runs this test (D4) is taken on the maintainer's standing instruction of
2026-11-11 (take the recommendation); D5 is recorded beside it.

## Not covered

Other pipelines of stand-ins that a later edit of `gate.yml` may add in a loop that reads its input (the stand-in
would read the loop's input; none exists today). The hosted Linux runner itself: D1 forces locally, on Windows, the
order that the runner produced by chance. The Studio tests that failed in the same run of pull request 44.
