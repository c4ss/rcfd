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

## Amendment 1 (2026-12-20): the strict acceptance, written before any run of the rows it adds

The lead's commit 26257f6de rewrote F-1243's acceptance (the maintainer, 2026-12-20) and the brief gained its STRICT
paragraph; both were merged here (97214249b) after the registration above was committed. The lead asked for this
amendment under the heading "Amendment before any run". That heading would not be true and is not used: when the
message came, D0 had been run (500 pipelines), D1 had been run (5 runs), the edit of the test (85e7830c3) and the new
test with its mutation (e4e9d4a92, D3) were committed, and D2 (50 runs) was running. Their numbers go in the addendum
as measured. No limit above is lowered; every row below is new or stricter, and none of them had been run when this
was written. D4, D5, D6, T1 and T2 had not been run; D4, T1 and T2 are replaced by rows below and are not run; D5 is
run once, before the change it leads to, as the record of that defect.

The conditions, named:

- **C-d** (d1b): the stand-in for `cargo` writes its line 0.3 s late in the head renders only (the driver of D1). It
  forces the order of the two lines that run 50295037059 had by chance. The recorded message is, at
  `test_gate_selection_f1186.py:463`: `Lists differ: [['ac[815 chars]{}, ["python -c import json,sys; sys.stdout.wr[3731
  chars]0'}]] != [['ac[815 chars]{}, ['cargo metadata --no-deps --format-versio[3731 chars]0'}]]`, first differing
  element 3 (`['fmt...`). The recorded run failed in the context `('schedule', 4, 4)`; under C-d the first context
  fails, so the context in the message differs and nothing else may.
- **C-t** (t3): the eight tests of the binary as eight processes started together (`<exe> <name> --exact`), as the
  gate starts them. A run is the t3 process of one round. The recorded message (artifact `test.log` of run
  49988511271, shard 1, line 3732) is: `panicked at crates\rcfd-api\tests\analysis_setup_f1123.rs:103:76: called
  Result::unwrap() on an Err value: Os { code: 3, kind: NotFound, ... }`.
- **C-m** (the record in `push-batch10c.log`): `analysis_setup_f1123.mutation.patch` applied, as the push script had
  it when it printed line 12262. The recorded message is `T3 e01: SU130 at cases/e01.setup.toml solid.case: MISSED`,
  `T3 limit 4 of 4: measured 3 of 4; MISSED` and the panic at `analysis_setup_f1123.rs:293:5`.

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| D1s | d1b of dad3f9b3c (before the edit; a clone in the scratch folder) under C-d, 200 runs | the rate r_d is measured; at least 1 failure, and every failure has the recorded message | acceptance (1) | 200 of 200 | 1 | code verification |
| D2s | d1b of the final head under C-d, N_d runs, N_d the larger of 1000 and 10 / r_d rounded up; the runs may be split over drivers running at once | N_d of N_d pass | acceptance (3) | all pass | 1 | code verification |
| D5s | 20 fresh checkouts, each made as the job `plan` of `pr-check.yml` makes its own: a new folder, `git init`, `git fetch --depth=2` of the merge commit from a bare copy by a `file://` address, `git checkout` of it; the merge commit joins a head branch that holds a merge of main (as `gh pr update-branch` adds) with a main that moved on; in each, `python -m unittest scripts/test_gate_selection_f1186.py -k d1b` | 20 of 20 run d1b and pass; an error of `setUpClass` or a skip is a failure | acceptance (4) | 20 of 20 after the change below | 1 | code verification |
| D7 | 10 dispatches of `ci.yml` on `gate/f1243-intermittent-d1b-t3` (it holds the merge commit 97214249b), one after the other (the workflow's concurrency group holds one run of a ref); a run may be cancelled by me once its job `scripts` has ended | the job `scripts` ends in success in 10 of 10, attempt 1 of each; its step `python -m unittest discover` is recorded beside it | acceptance (4) | the step 10 of 10; the job fails at its last step if `docs/adr/index.md` is not current on the branch, which rule 9 leaves to the lead | 1 | code verification |
| T1s | the test file as before d67838d7e (lines `:110` to `:112`; not committed, restored after the build) under C-t, 200 rounds | the rate r_t of failed t3 processes is measured; at least 1 failed t3 process has the recorded message | acceptance (1) | r_t about 0.4 | 1 | code verification |
| T2s | the binary of the head under C-t, N_t rounds, N_t the larger of 1000 and 10 / r_t rounded up | 0 failed processes of 8 N_t; t3 N_t of N_t | acceptance (3) | 0 | 1 | code verification |
| T4 | the whole binary of the head with its default threads, 200 runs | 200 of 200 end with exit 0 and 8 passed | acceptance (5) | 200 | 1 | code verification |
| T5 | the whole binary of the head with `--test-threads=1`, 200 runs | 200 of 200, as T4 | acceptance (5) | 200 | 1 | code verification |
| T6 | under C-m (not committed, restored after the build): t3 alone, 200 runs; then the patch taken out, the rows T2s, T4 and T5 being its runs after | 200 of 200 fail with the recorded message of C-m | acceptance (1); line 13167 of the log ("failed as expected") | 200 of 200 | 1 | code verification |

Retries are 0 in every row; a re-run counts as a failure; none of these limits is changed after its first run.

**The change D5s is expected to need.** D5 (above, once, unchanged) is expected to show `setUpClass` failing, the
commit 3fd054ea0 being absent from a checkout of depth 2. If so, the text of `gate.yml` at 3fd054ea0 is committed as
the file `scripts/test_gate_selection_f1186.base.yml`, byte for byte the output of
`git show 3fd054ea0:.github/workflows/gate.yml`, and `setUpClass` reads that file in place of the `git show`; this is
a second edit of the existing test file, its own commit, listed for the maintainer. The new test file checks the
committed text against `git show` wherever the commit is present (in `ci.yml`'s checkout it is). No assertion of
the existing file changes. `ci.yml`'s `fetch-depth: 0` is left as it is (a workflow step).

**Decision rule, replacing the one above.** **Done** only if every row of this amendment meets its limit, D3 holds on
the final head, and the acceptance's clause (6) is answered in the addendum. Anything missed: **partial**. Two things
are left to the lead's reading and are not decided here: whether C-d, which forces the order and does not wait for
it, is a reproduction in the sense of clause (1) (D0 found the order turned by chance in 0 of 500 on this machine);
and clause (2) for t3 where, as the logs read, the only cause is the one d67838d7e already removed.

## Amendment 2 (2026-12-20): T1s missed its message clause; a corrected condition, written before its runs

T1s was run once: 736 of 1600 processes failed, t3 in 131 of 200 rounds (r_t = 0.655). Its second clause is
**missed**: no failed t3 process had the recorded message. The 131 were at `:54:55` (the copy into the folder; OS
errors 32 and 3, 75 processes), `:69:57` (the snapshot; OS error 32, 55) and `:48:33` (OS error 183, 1); none at
`:103:76`. T1s is not re-run and its limit stands as missed. T2s, run before this was written, had 0 failed of 8000.

Diagnosis. C-t starts the eight processes in the same instant, so they collide while each is still copying the
project into the one folder (`run()`, `:113` to `:120`). The recorded failure is later in `run()`: the read of a
set-up file at `:103`, in the loop of `:123` to `:126`, with the folder gone (OS error 3). That needs a process that
starts while t3 is past its copy and removes the folder under it (`:113`). The log of run 49988511271 has that
order (ADR 1234, "What was read"): t3 failed 0.4 s after its start at 33.0, and t5, which ended at 34.6 after 1.2 s,
started at 33.4, the instant t3 failed; a clean test of this binary took 1.1 to 1.2 s there, so t5 started when t3
was 0.4 / 1.1 = 0.36 of the way through.

- **C-t2**: t3 is started as its own process; t5 is started d seconds after it; both use the binary under test. d is
  0.36 of the mean wall time of t3 alone, measured first over 20 runs of the binary before d67838d7e, one after the
  other (a measurement of the machine; d is then fixed and not searched).

| id | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| T1t | the binary before d67838d7e under C-t2, 200 rounds | the rate r_t2 of failed t3 processes is measured; at least 1 failed t3 process has the recorded message (`:103:76`, OS error 3) | acceptance (1); rule 2 (a corrected set-up) | r_t2 above 0.5 | 1 | code verification |
| T2t | the binary of the head under C-t2 with the same d, N rounds, N the larger of 1000 and 10 / r_t2 rounded up | 0 failed processes of 2 N; t3 N of N | acceptance (3) | 0 | 1 | code verification |

If T1t has no failure with the recorded message, clause (1) is not met for t3 and the item is partial; d is not
varied after the run.

## Addendum 1: results (2026-12-20)

Head of the test files: 7f8dab23b (every run after the fix used the files of that commit; later commits are records).
Retries 0 everywhere; no row was run twice. Logs and drivers are in the scratch folder (`d_driver.py`, `t_driver.py`,
`t_stagger.py`, `d7.sh`, `mk_origin.sh`, `shallow.sh`, and one log per row).

### d1b

Cause, in the code: `gate.yml:225` to `:226` (`cargo metadata ... | python -c ...`) is rendered with both commands
replaced by shell functions that each append a line to `$PLAN` (`test_gate_selection_f1186.py`, `PRELUDE`). The two
members of the pipeline run at once and nothing ordered the appends. Fix, in the stand-in and not in the assertion
(85e7830c3): the stand-in for `python` reads its input to the end when the input is a pipe, and `bash_step` gives bash
an empty input. The second defect (D5): `setUpClass` read the base with `git show 3fd054ea0`, absent from a checkout
of depth 2; the base text is now the committed file `scripts/test_gate_selection_f1186.base.yml` (b41aaa536), equal
to the `git show` output (checked by the new test wherever the commit is present, and in the 10 hosted runs).

| id | limit | measured | met |
|---|---|---|---|
| D0 | a search | 0 of 500 plans had `python` first (this machine, Windows) | recorded |
| D1 | 5 of 5 fail at `:463`, the two lines of `fmt` turned | 5 of 5, the message of run 50295037059 character for character apart from the context `('schedule', 4, 1)` | met |
| D2 | 50 of 50 pass | 50 of 50 (on 85e7830c3's file) | met |
| D1s | r_d measured; at least 1 failure; every failure has the recorded message | 200 of 200 failed, r_d = 1.0; 200 of 200 with the recorded `Lists differ` line and element 3 | met |
| D2s | N_d = 1000; 1000 of 1000 pass | 1000 of 1000 (four drivers of 250 at once, 18 renders in every run) | met |
| D3 | passes; fails with the committed mutation | 2 tests pass; with the patch `FAILED (failures=1)` (the plan is `python b` before `cargo a`) | met |
| D5 | a record | `setUpClass` error: `git show 3fd054ea0:...` exit 128, 0 tests ran (shallow, 3 commits, base absent) | recorded |
| D5s | 20 of 20 run d1b and pass | 20 of 20 (`Ran 1 test`, `OK`, no skip), each a new folder, shallow, 3 commits, base commit absent; merge commit 88e0cdecd over head 7f8dab23b | met |
| D6 | no failure, no error | 23 tests, OK, 5 skipped (the five registered skips of the file) | met |
| D7 | the job `scripts` succeeds in 10 of 10 | **job: 0 of 10** (failure at its last step, `process_report.py --check`: `docs/adr/index.md` not current); step `python -m unittest discover`: 10 of 10 success, 540 tests, OK, 11 skipped. Runs 50624778418, 50624986354, 50625221608, 50625486995, 50625735121, 50625958789, 50626231859, 50626502393, 50626719760, 50626971400, each attempt 1 on 7f8dab23b, each cancelled by me after the job ended | **missed** |

D4 was replaced by D5s and D7 and not run.

### t3

Clause (6). The earlier fix is d67838d7e (ADR 1234, 2026-12-17 11:07 UTC): the project folder
`CARGO_TARGET_TMPDIR/f1123/proj`, which every process of the binary removed and rebuilt, became
`proj_<process id>`. What it missed in t3: nothing that these runs can find. The hosted failure (run 49988511271) was
on e17757d3e, which does not hold that commit. The failure in `push-batch10c.log` is not a failure of the test: it is
the committed mutation MU1 applied by the push script, which line 13167 of the log records as "failed as expected"
(T6 reproduces its message). What the fix leaves: one folder of about 170 kB per test process under
`target/tmp/f1123`. No file of `analysis_setup_f1123` was changed in this work.

| id | limit | measured | met |
|---|---|---|---|
| T1s | r_t measured; at least 1 failed t3 with the recorded message | r_t = 131 of 200 = 0.655 (736 of 1600 processes); 0 with the recorded message (`:54:55` 75, `:69:57` 55, `:48:33` 1) | **missed** (second clause; amendment 2) |
| T2s | 0 failed of 8000; t3 1000 of 1000 | 0 of 8000; t3 1000 of 1000 (run before T1s gave r_t; N_t = 1000 either way) | met |
| T1t | r_t2 measured; at least 1 failed t3 with the recorded message | d = 0.2725 s (t3 alone: mean 0.757 s over 20); t3 failed 154 of 200, r_t2 = 0.77; 112 with the recorded message (`:103:76`, OS error 3); 39 at `:103:76` with OS error 2, 3 with OS error 32; t5 0 of 200 | met |
| T2t | 0 failed of 2000; t3 1000 of 1000 | t3 0 of 1000 failed, t5 0 of 1000 | met |
| T4 | 200 of 200, 8 passed | 200 of 200 | met |
| T5 | 200 of 200 with `--test-threads=1` | 200 of 200 | met |
| T6 | 200 of 200 fail with the message of C-m | 200 of 200: `T3 e01: SU130 at cases/e01.setup.toml solid.case: MISSED`, `T3 limit 4 of 4: measured 3 of 4; MISSED`, panic at `:293:5` | met |

### Deviations and what was not run

- Amendment 1 was written after D0, D1 and during D2, not before any run (said in it). The acceptance says no limit
  is amended after the first run; the limits were raised, none lowered, at the lead's message.
- D2s and T2s were started before the rate that sets their N was known; both rates gave N = 1000.
- One uncounted run of the head binary (8 passed) was made to see that it starts. A first start of T4, T5 and T2s
  ended before any process ran (a relative path of the binary); it was started again with the full path.
- The binaries before d67838d7e and under MU1 were built from edits that were not committed; the files were restored
  (`git status` clean). The build used one job (free memory was 1.1 GB).
- D7's runs were dispatched on a branch (`workflow_dispatch`), not on a pull request's merge ref; no pull request was
  opened. The ten runs' other jobs were cancelled with the runs.
- Not run: the hosted gate (`gate.yml`): no Rust file is changed by a commit. The workspace suite. `cargo fmt` and
  clippy (no crate touched). The natural rate on a Linux runner before the fix (it would need a second branch).
- `git apply --check`: 349 of 351 tracked patches apply; `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch`
  and `crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch` do not, on main as here (neither touches a
  file of this work). `python scripts/process_report.py --check`: 1 failure, `docs/adr/index.md` not current (the
  lead's). `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1248-F-1243.json`: accepted.

Size (agent), actual: partial; 0; 1; 2; about 150000

### Edits of an existing test file, for the maintainer

Both in `scripts/test_gate_selection_f1186.py`; no assertion, expected value or skip is changed.

1. 85e7830c3. Old: `python() { echo "python $*" >> "$PLAN"; }`. New: a comment line and
   `python() { if [ -p /dev/stdin ]; then cat > /dev/null; fi; echo "python $*" >> "$PLAN"; }`. In `bash_step`,
   `subprocess.run(...)` gains `stdin=subprocess.DEVNULL`. Reason: the order of the two recorded lines of a pipeline
   was left to the scheduler.
2. b41aaa536. Old: `cls.base = subprocess.run(["git", "show", f"{BASE}:.github/workflows/gate.yml"], ...).stdout
   .decode("utf-8").replace("\r\n", "\n")`. New: `BASE_YML` names `scripts/test_gate_selection_f1186.base.yml` (new
   file, the bytes of that `git show`), and `cls.base` is that file's text with the same replacement. Reason: a
   checkout without the commit 3fd054ea0 could not run the class.

New files: `scripts/test_gate_render_order_f1243.py` and its `.mutation.patch` (e4e9d4a92, 7f8dab23b).

### Decision

**Partial**, by the rule of amendment 1: D7's limit is missed (the job, at a step outside the tests), and T1s missed
its message clause (T1t, registered after it, met it). Every other row is met.

### Open questions for the maintainer

1. Is the forced order (C-d: 200 of 200 with the recorded message) a reproduction under clause (1), when the order
   turned by chance in 0 of 500 on this machine and the hosted rate before the fix was not measured? Options: (a)
   yes, the message and the mechanism are those of the run; (b) no, measure it on a Linux runner from a branch
   holding dad3f9b3c's test file. Recommendation: (a).
2. D7: (a) the lead brings `docs/adr/index.md` up to date at merge and dispatches `ci.yml` ten times on a branch with
   a merge commit, the job then being judged whole; (b) the step's 10 of 10 is taken as the clause. Recommendation:
   (a).
3. `ci.yml`'s `fetch-depth: 0` for the job `scripts` (ADR 1235) is no longer needed by this test file. Options: (a)
   leave it; (b) remove it in a commit of the lead's. Recommendation: (a), other script tests were not checked.

### For the lead: roadmap entries

Status proposed: partial. Note:

> ADR 1248, 2026-12-20, partial: d1b failed because gate.yml's step fmt pipes one recorded stand-in into another (cargo metadata | python -c) and nothing ordered their two appends to the plan; with the stand-in for cargo 0.3 s late in the head renders the recorded message came in 200 of 200 runs before the fix and 0 of 1000 after (the stand-in for python now reads a pipe to its end), d1b passes 20 of 20 fresh depth-2 merge-ref checkouts (the base gate.yml is a committed file) and the unittest step of 10 of 10 hosted runs, but the job of those runs ended in failure at its process report step (docs/adr/index.md not current on the branch). t3's hosted failure is the shared folder that d67838d7e (ADR 1234) removed, reproduced with the recorded message in 112 of 200 staggered rounds before it and 0 of 1000 after, 0 of 8000 with eight together, 200 of 200 whole-binary runs in each thread mode; the push log's t3 failure is the committed mutation failing as expected.

Gap:

> Clause (4): the job `scripts` of ci.yml ended in failure in 10 of 10 hosted runs on gate/f1243-intermittent-d1b-t3, at `process_report.py --check` (docs/adr/index.md not current, the lead's page); its unittest step passed 10 of 10. Missing: 10 of 10 successful runs of the job on a branch with a merge commit where that page is current. Also for the lead: whether the forced order (0 of 500 by chance locally) is a reproduction under clause (1).

Follow-ups: none. The same entries are in `docs/roadmap/proposals/1248-F-1243.json`.

## Addendum 2: D7 repeated by the lead after merge (2026-12-20)

Ten sequential dispatches of `ci.yml` on `gate/f1243-intermittent-d1b-t3` at fca4b2ab6 (main after batch 12, `docs/adr/index.md` current), each cancelled after the job "gate and release script self-tests" ended: the job succeeded in **10 of 10**, attempt 1 of each, and its step `python -m unittest discover` succeeded in 10 of 10. Runs: 50688405500, 50688624449, 50688864357, 50689151922, 50689429081, 50693570254, 50693833690, 50694063398, 50694297101, 50694512326.
D7 is met on this repeat. The item stays partial: the first counted D7 run missed its limit, and a re-run does not undo a miss under the strict rule, and T1s was missed too.
