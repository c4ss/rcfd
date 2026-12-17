# ADR 1234: flaky tests registration: three tests that fail at random, each with its cause, a measured before and a measured after

Status: **REGISTERED 2026-12-17, written before any code of this work and before any run of its checks.** Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/flaky-tests-three.md` ([the brief](briefs/flaky-tests-three.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `flaky-tests-three`, at
a62342f36, the commit of the brief, on main at 1882df0c9. Items: none. Scratch folder
`E:/projects/cfd/w49i-work/flaky-tests-three-scratch`.

Size (agent): partial; 1; 0; 1; 120000

## Why

A check that is required on pull requests must not fail by chance. Three tests are known or suspected to: two fail at
random on main, one failed once in the hosted run 49988511271. The brief asks for the cause of each, removed, with the
failure rate measured before and after.

## What was read

AGENTS.md, the rules (version 7) and the brief, in full. `crates/rcfd-runner/tests/runner_w47b.rs` lines 1 to 330 and
its uses of `sample_concurrency`, `pause` and `cancel`; `crates/rcfd-runner/src/client.rs` lines 425 to 500;
`crates/rcfd-cli/tests/w49j_warnings.rs` and `crates/rcfd-api/tests/analysis_setup_f1123.rs` in full;
`check_only` in `crates/rcfd-api/src/runctl.rs`, `pressure_lag_preflight`, `lag_watch_solver` and
`settled_dt_estimate` in `crates/rcfd-api/src/sim.rs`, `lag_preflight_with` in `crates/rcfd-fv/src/pimple.rs`;
`scripts/gate_test.py` (`limit_s`, and `one`, which starts each test as its own process with `--exact
--test-threads=1`); the head of `.github/workflows/gate.yml` (`RUST_TEST_THREADS: "3"`: three test processes at once);
the failed log of run 49988511271 (`gh run view 49988511271 --log-failed`); the earlier records of test 1 in ADR 0191
(addendum, "a known flake"), ADR 0196 ("its negative control's OS sampler saw 0 solver processes ... 3 of 8 passed ...
every failure was the same (the sampler saw 0, once 1)") and ADR 1151 (run 49878880313, `runner_w47b.rs:266`); ADR 0172,
rows LS1 to LS7 and their results (K1 rho 4.358667, C-small rho 0.0009, against the level 1.3); ADR 1113 as the model of
this record.

From the log of run 49988511271, shard 1: `analysis_setup_f1123::t3_...` FAILED after 0.4 s at 07:46:33.4, `t5_...` ok
after 1.2 s at 07:46:34.6 and `t1_...` ok after 1.1 s at 07:46:35.8. A process that ends at 34.6 after 1.2 s started at
33.4: t5 started while t3 was ending, and t3 was started within the second before it.

## The three tests: cause from the code, confirmation, change

1. **`rcfd-runner` `runner_w47b::s1_concurrency_never_exceeds_max_runs`** (ADR 0123, S1). Every recorded failure is the
   assertion of the negative control (`runner_w47b.rs:266`, "the sampler does not see an over-subscription of 2").
   Cause, from the code: `sample_concurrency` (`runner_w47b.rs:224` to `243`) takes its first sample of the OS process
   list when it is entered, before the runner has launched anything, and the next one no sooner than 200 ms after the
   previous `tasklist` call returned (`:231` to `:235`); it returns as soon as every run is terminal (`:237`). The
   negative control (`:259` to `:269`) submits three runs of `long_steps() / 4` steps (2 000 in release) of a 12 x 12
   cavity and asserts `os3 > 2`. Nothing ties the life of the three solver processes to the times of the OS samples:
   when the three run and end between two samples the control sees fewer than 3 and fails, although the runner did run
   three at once. The product is not at fault. The assertion of the main part that the queue filled both slots
   (`:255`) rests on the status sample alone, every 20 ms, and no recorded failure is at that line.
   Confirmation (R1): the unchanged test in a loop; every failure must be at line 266.
   Change (the test file, its own commit): the three runs of the negative control no longer end on their own
   (1 000 000 000 steps) and are cancelled by the sampler's caller at the first sample at which the sampler has seen 3
   by status and more than 2 by the OS; the sampler then returns when all three are terminal, as before. For that,
   `sample_concurrency` becomes a wrapper of a function with one more argument, a closure called after each sample
   with the two maxima; the two other callers (`:252`, `:703`) are unchanged. Every assertion and limit stays as it is,
   among them `st3 == 3 && os3 > 2` and the 300 s timeout. What the control shows is unchanged (the same sampler sees 3
   under `max_runs = 3`); it no longer depends on how fast the solver is: a sampler that does not see three fails at
   the 300 s timeout and cannot pass.
2. **`rcfd-cli` `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step`** (ADR 0172, LS-CLI). The brief gives no
   message, and no record of a failure of it was found in the repository. The cause is not known from the code: the
   test calls `rcfd check` twice on the cylinder example with a 64 x 256 mesh and counts the SV301 rules; the estimate
   behind SV301 is far from its level on both sides (ADR 0172: 4.36 and 0.0009 against 1.3), so a rounding difference
   between thread counts cannot turn it. What is left is a failure of the process itself (exit status, an output that is
   not JSON) or a time limit of the caller. Confirmation (R2) is therefore a search: the unchanged test in the three
   conditions it is run in, with the message of every failure kept. Its cause and change are written as an amendment
   to this record before any edit for it. If R2 shows no failure, nothing is edited for test 2 and that is reported
   (the brief: "if a test cannot be made deterministic, say so"; here: not reproduced).
3. **`rcfd-api` `analysis_setup_f1123::t3_a_mode_whose_case_is_absent_is_refused`** (ADR 1079, F-1123). Cause, from
   the code: `run()` (`analysis_setup_f1123.rs:106` to `153`) builds its project in the one folder
   `CARGO_TARGET_TMPDIR/f1123/proj` (`:109`), which every process of this binary names alike, removes it first
   (`:110`), copies the meshes and cases into it (`:113` to `:117`) and reads them back (`:118` to `:138`). The gate
   starts one process per test, three processes at once (`scripts/gate_test.py`, `one`; `gate.yml`,
   `RUST_TEST_THREADS`), so one process's `remove_dir_all` can run while another copies into the folder or reads from
   it; the log above shows t3 and t5 overlapping. Under `cargo test` the eight tests share one process and one
   `OnceLock`, which is why the push checks do not see it. The fault is in the test. Confirmation (R3): a forced
   interleaving of the unchanged binary. Change (the test file, its own commit): the folder is named by the process,
   `proj_<pid>` in place of `proj`, as `w49j_warnings.rs:14` and `runner_w47b.rs:106` name theirs; nothing else.

## Checks (rule 14)

All in the release profile, on the binaries `cargo test --release --no-run` builds, each test started as the gate
starts it (`<binary> <test> --exact --test-threads=1`) unless the row says otherwise. N is fixed here.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | unchanged test 1, 50 runs one after the other | at least 1 failure, and every failure is the assertion at `runner_w47b.rs:266` | the brief ("reproduce the failure (a loop of at least 50 runs ...)"); ADR 0196 (5 of 8 failed) | about 25 failures | 1 | code verification |
| A1 | test 1 after its change, 100 runs one after the other | 0 failures in 100 | the brief ("0 failures in N runs") | 0 | 1 | code verification |
| M1 | scratch copy: test 1 after its change with the negative control under `base_config(2)`, 1 run | fails (the sampler does not see 3; the 300 s timeout) | the brief (the control must still be able to fail) | fails | 1 | code verification |
| F1 | every test of `runner_w47b` after the change, once (`cargo test --release -p rcfd-runner --test runner_w47b`) | S1 and S9 (the other caller of `sample_concurrency`) pass; any other failure is listed as a finding, not fixed | rule 7 | pass | 1 | code verification |
| R2a | unchanged test 2 alone, 100 runs one after the other | a search: failures counted, each with its message | the brief | unknown | 1 | code verification |
| R2b | the three tests of `w49j_warnings` as three processes started together, 50 rounds | a search, as R2a | the brief; `gate.yml` (three at once) | unknown | 1 | code verification |
| R2c | the whole binary `w49j_warnings` with its default threads (as `cargo test` runs it), 50 runs | a search, as R2a | the brief | unknown | 1 | code verification |
| A2 | test 2 after its change, in the condition of R2 that failed most often, 100 runs or rounds | 0 failures in 100 | the brief | 0 | 1 | code verification |
| R3 | unchanged `analysis_setup_f1123`: its eight tests as eight processes started together, 50 rounds (400 processes) | at least 1 failed process, and every failure names a missing path or file under `f1123/proj` | the brief (a forced interleaving); run 49988511271 | more than 50 failed processes | 1 | code verification |
| A3 | the same eight processes together after the change, 100 rounds (800 processes); then three together (t3, t5, t1, as in the run), 100 rounds | 0 failures in 800 and 0 in 300 | the brief | 0 | 1 | code verification |
| F3 | `cargo test --release -p rcfd-api --test analysis_setup_f1123` after the change, and the committed `analysis_setup_f1123.mutation.patch` applied on a scratch copy | 8 of 8 pass; with the patch t3 fails | rule 7; rule 16 | as limited | 1 | code verification |
| B | `cargo test -p rcfd-api --release --test baseline_hashes` | passes, the file untouched | rule 3; the brief | passes | 1 | unchanged default output |
| G | the one hosted gate on the final head: `git push origin HEAD:refs/heads/gate/flaky-tests-three`, `gh workflow run gate.yml --ref gate/flaky-tests-three -f os=windows-latest -f shards=4` | no failed test; the three tests ran ok | the brief | no failed test | 1 | code verification |

If the rate measured in R1 or R3 is below 0.07 per run (so that 100 clean runs would not rule it out at 1 in 1 000:
0.93^100 = 0.0007), N of the matching A row is raised to the least N with (1 - rate)^N below 0.001, by an amendment
written before the A run. A row whose limit is not met is not re-run: a different cause is written as an amendment
before any corrected run (rule 2).

Also run: `rustfmt --check --edition 2021` on every tracked .rs file of each crate touched; `cargo clippy -p <crates
touched> --all-targets -- -D warnings`; `git apply --check` on every tracked `*.mutation.patch`;
`python scripts/process_report.py --check`. Local runs use `CARGO_BUILD_JOBS=2` and a target folder under the scratch
folder. Not run locally: the workspace suite, `docs_site` (this record's links are checked by hand).

## Negative controls and mutations (rule 16)

R1, R2 and R3 are the runs of the code before each change, which the change must turn. M1 is the planned mutation of
the changed test 1. For test 3 the mutation of its change is the test before it (R3). Committed mutation: none new is
planned, since no library code is planned to change; `analysis_setup_f1123.mutation.patch`, already beside test 3, must
still apply and still fail t3 (F3). If an amendment for test 2 changes library code, it names a committed mutation
beside the test that catches it.

## Edits of existing test files

Rule 2 forbids them; the brief allows them here where the fault is in the test, each as its own commit, least in
extent, with every assertion and limit kept, and listed with old and new lines in the addendum for the maintainer, who
is asked at merge. The lead does not approve them. Planned: `runner_w47b.rs` (test 1), `analysis_setup_f1123.rs`
(test 3); for test 2 by amendment only.

## Decision rule

No item, so the outcome is per test. A test is **fixed** if its R row confirmed the cause, its A row had 0 failures
and G ran it ok. **Not reproduced** if its R row had no failure: nothing is edited, and it stays a finding. **Not
fixed** if its A row has a failure: the edit is reported with the count, and quarantine is proposed with the reason,
not done. The work as a whole is **done** when all three are fixed and G has no failed test, else **partial**.

## Not covered

Other tests that fail at random (among them the other timing tests of `runner_w47b` that ADR 0191 names). The Linux
gate. The assertion at `runner_w47b.rs:255`, which has no recorded failure. No roadmap entry and no proposal file: the
work has no item, and a proposal of form 1 names one.
