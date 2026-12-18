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

## Amendment 1 (2026-12-17): R1 did not reproduce here; a record of test 2's failure was found

Written after R1 and R3 and while R2a to R2c run, before any run it registers and before any edit for test 1 or
test 2 is committed. Nothing above is changed.

**R3** met its limit (177 of 400 processes failed; the numbers are for the addendum). The edit of test 3 is committed
(d67838d7e).

**R1: 0 failures in 50 runs; its limit (at least 1) is not met.** On this machine the sampler sees all three: one
further run with its output shown printed `S1 negative control max_runs 3: status 3, OS 3`, and one `tasklist` call
takes 0.16 s. Read afterwards, the hosted records kept under `w49i-work` (the `times.tsv`, `progress.log` and
`test.log` of 58 distinct Windows shard runs that ran the test): 2 FAILED, 56 ok. Both failures print the sampler's
own numbers: run 49878880313 (head 130d5b89b) `S1 max_runs 2: max by status 2, max by OS 2, 93 samples` then
`S1 negative control max_runs 3: status 3, OS 2`, 8.6 s; the run on head 405cb430b `... 46 samples` then
`status 3, OS 1`, 12.3 s. Passing runs take 4.8 to 5.3 s. So where it failed the three runs were all running at once
by the status sample (every 20 ms) while no OS sample (every 200 ms and one `tasklist` call) met three live
processes, on a runner that was slower than usual at that moment. That is the cause as registered, read from the
hosted output; what this machine lacks is the slowness.

Corrected confirmation, in place of R1 (the brief allows a forced interleaving): the hosted condition, which is a
runner of 4 virtual processors with three test processes at once (`gate.yml`). The parameters are those two numbers,
not searched.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1b | unchanged test 1: three processes started together, each confined with its children to 4 logical processors (`start /affinity F`), 34 rounds (102 processes) | at least 1 failure, and every failure is the assertion at `runner_w47b.rs:266` | the brief; `gate.yml` (the runner, three at once) | a few failures | 1 | code verification |
| A1b | test 1 after its change, in the condition of R1b, 34 rounds (102 processes); replaces the condition of A1 | 0 failures in 102 | the brief | 0 | 1 | code verification |

A1 as registered (100 runs one after the other) is still run. Decision rule for test 1, amended before R1b: the two
hosted failures with their printed counts stand as the measured before (2 of 58) and as the confirmation of the cause,
whether or not R1b fails here; the change of test 1 is made in either case, and the report says which of the two was
reproduced on this machine. With a hosted rate near 0.03, no local count of clean runs proves the hosted rate is
zero; that rests on the change making the control independent of timing, and on G.

**Test 2: the record.** One hosted failure was found under `w49i-work/f1203-swirl-check-in-case-tree-scratch/run`
(head 87d536bb0, shard 1; 1 FAILED and 57 ok over the 58 shard runs read). `test.log`: `panicked at
crates\rcfd-cli\tests\w49j_warnings.rs:186:9: assertion left == right failed: left: 1 right: 0` with an empty
message: `rcfd check` ended with exit status 1 and wrote nothing to standard error. `progress.log`: the test FAILED
after 3.2 s at 0:28:06 (a passing run takes 10 to 17 s there), and the next line is
`cancel_held_f262::e1_a_cancelled_held_run_is_consistent_at_the_first_terminal_read` ok after 14.8 s at 0:28:07.

**Cause proposed, from the code.** `rcfd check` has no path that returns 1 in silence: its failures print to standard
error, and a panic is status 101. Status 1 with no output is what `taskkill /PID n /F` leaves. The tests of
`rcfd-runner` end by killing the solver processes they recorded, by pid: `cancel_held_f262.rs:110` to `114` goes
through the 20 solver pids of E1 and kills each one for which `sys::pid_alive(p, "rcfd")` holds;
`runner_w47b.rs:195` to `199`, `contract_w48a.rs:137` to `141` and `residuals_correctors_w48z.rs:143` to `147` do the
same over every pid their project launched, and the unit test at `crates/rcfd-runner/src/runner.rs:1530` to `1534`
likewise. `pid_alive` (`crates/rcfd-runner/src/sys.rs:135`) asks only whether a process with that pid and the image
name `rcfd.exe` exists; its own comment says "a recycled pid of another process with the same name reads as alive".
Those solvers have exited, Windows gives their pids to new processes, and when the new process is another test's
`rcfd.exe` it is killed. E1 ended one second after the victim died. The fault is in those tests' clean-up, not in
test 2 and not in the product: the runner itself tells a live solver by the liveness file it alone holds
(`sys::alive_file`, `sys::held`, ADR 0229 D3), whatever its pid.

A diagnostic already made, before this amendment and so not a registered run: the unchanged test 2 with its own
`rcfd.exe` child killed by `taskkill /PID <pid> /F` 1.5 s after the start gives the recorded message exactly
(`w49j_warnings.rs:186:9`, left 1, right 0, empty text), in 2.2 s.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K2 | the unchanged `cancel_held_f262::e1...` 40 times one after the other, while three loops start the first `rcfd check` command of test 2 again and again (each with its Windows pid, exit status and bytes of standard error logged) | a search: victims that end with status 1 and empty standard error; at least 1 confirms the cause on this machine; every other victim ends with status 0 | the brief (a forced interleaving) | unknown: it needs Windows to hand a victim one of E1's 20 pids | 1 | code verification |
| A2 | K2 again with the clean-up changed, the same 40 runs (more by the rule of the registration if K2's rate asks for it); replaces A2 of the registration | 0 victims with status 1 | the brief | 0 | 1 | code verification |

**Change for test 2, made only if K2 has a victim** (existing test files, one commit per file, least in extent, every
assertion kept): each of the four clean-up sweeps named above kills a recorded pid only when the liveness file of
its run (`.rcfd/alive/<run id>`) is not known to be free (`sys::held(..) != Some(false)`; where the platform has no
such file the name check stands as before). The unit test in `runner.rs` gets the same line. No library code changes.
If K2 has no victim, nothing is edited for test 2: the cause stays "supported by the hosted record and the
diagnostic, not reproduced here", and the sweeps are named in the report with this proposed change for the
maintainer to decide.

Not covered, added: the other kills by recorded pid in the runner tests that have no name check
(`runner_w47b.rs:191`, `output_w48l.rs:146`, `runner_wfix.rs:188` and `228`, `rcfd-mcp` `runner_stdio_w48l.rs:42`),
which kill the pid of a run whose status is not terminal; and `sys::pid_alive` itself, which the product also uses.

Size (agent), unchanged: partial; 1; 0; 1; 120000

## Amendment 2 (2026-12-17): R1b did not reproduce either; a forced slow process list

Written after R1b and R2a to R2c, before the run it registers. Nothing above is changed.

R1b: 0 failures in 102 processes (mean 8.5 s a process, against 6.0 s in R1). R2a, R2b, R2c: 0 failures in 100, 150
and 50 processes. By amendment 1 the hosted records stand as the before of test 1 and its change is made. What is
still missing is a run on this machine that the unchanged test fails and the changed test passes. The registered
cause says which condition that is: an OS sample that takes long against the life of the three runs. It is forced
directly:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1c | unchanged test 1, 30 runs one after the other, with a program `tasklist.exe` beside the test binary (where `std::process::Command` looks first) that waits 1.0 s and then runs the system's `tasklist` with the same arguments | at least 1 failure, and every failure is the assertion at `runner_w47b.rs:266` | the brief (a forced interleaving); amendment 1 (the hosted failures) | most runs fail | 1 | code verification |
| A1c | test 1 after its change, the same 30 runs with the same program | 0 failures in 30 | the brief | 0 | 1 | code verification |

The 1.0 s is fixed here from the hosted numbers, not searched: the failed hosted runs took 3.4 s and 7.1 s longer
than a passing one over a few OS samples each, so a process list there took of the order of a second. The program
only delays; the list it returns is the system's. A failure at another line (for one, `:255`, whose status sample is
also held up by the delay) is not a met limit: it is reported as a finding about that line.

Size (agent), unchanged: partial; 1; 0; 1; 120000

## Amendment 3 (2026-12-17): the change of test 1 as registered is refused by the case tree; the affinity runs did not read the outcome

Written after R1c, A1c, A1 and A1b, before any corrected run and before the edit of test 1 is committed. Nothing
above is changed.

R1c met its limit: 30 failures in 30, every one at `runner_w47b.rs:266` (28 with `status 0, OS 0`, one each with
status 1 and 2). In all 30 the main part printed `max by status 2, max by OS 0`: with a slow process list the main
check's `os <= 2` holds because the OS sample saw nothing, which is what the negative control is there to expose.

**A1c: 30 failures in 30. A1: 100 failures in 100. Limits missed; the change as registered is defective.** Every
failure is the same assertion (now at line 284) with `status 0, OS 0`: the three runs of the control ended at once.
Cause, confirmed by one call of the solver: `rcfd run ... --set solver.max_iterations=1000000000` ends with status 3,
`1000000000 outside [Some(1), Some(10000000)]`. The registered step count is refused by the case tree. The defective
edit was never committed.

**R1b and A1b are void.** A1b reported 0 failures in 102 with the binary that failed 100 of 100 in A1: under
`cmd /c start /b /wait /affinity` the exit status of the test does not come back. R1b's "0 in 102" is therefore not
a measurement, and the sentence of amendment 2 that rests on it is withdrawn.

Corrected change of test 1: as registered, with 10 000 000 steps (the largest the case tree allows) in place of
1 000 000 000. Arithmetic: the solver alone takes 0.18 s for 2 000 steps of this case here, process start included,
so 10 000 000 steps take at least 900 s, three times the sampler's 300 s timeout. The control does not rest on that
margin: if the three runs did end before they were seen, the assertion fails as it does today; it cannot pass
without the sampler having seen three.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1d | R1b again (unchanged test 1, three processes together, each confined to 4 logical processors, 34 rounds), the outcome read from the test's own last line (`test result: ok. 1 passed`) | a search: failures counted, each with its line; a failure anywhere but `:266` is reported | amendment 1 | unknown | 1 | code verification |
| A1c2 | test 1 after the corrected change, 30 runs with the slow `tasklist` of R1c | 0 failures in 30 | the brief | 0 | 1 | code verification |
| A1-2 | test 1 after the corrected change, 100 runs one after the other | 0 failures in 100 | the brief | 0 | 1 | code verification |
| A1d | test 1 after the corrected change in the condition of R1d, 34 rounds (102 processes), outcome read as in R1d | 0 failures in 102 | the brief | 0 | 1 | code verification |

M1 and F1 are run on the corrected change. The decision rule of amendment 1 for test 1 stands.

Size (agent), unchanged: partial; 1; 0; 1; 120000

## Amendment 4 (2026-12-17): N of the after run in the hosted condition

Written after R1d, A1c2, A1-2 and A1d, before the run it registers. Nothing above is changed. R1d: 3 failures in
102 processes, all at `runner_w47b.rs:266` (rate 0.029, as on the hosted runners: 2 of 58). A1c2, A1-2 and A1d: 0
failures in 30, 100 and 102. The edit of test 1 is committed (c. the commit after amendment 3). By the rule of the
registration a rate below 0.07 asks for the least N with (1 - rate)^N below 0.001: ln(0.001) / ln(1 - 3/102) = 232.
A1d's 102 processes are short of it.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1e | A1d continued: 50 further rounds (150 processes) in the same condition with the same binary | 0 failures in 150, so 0 in 252 with A1d | the registration (the rule on N) | 0 | 1 | code verification |

Size (agent), unchanged: partial; 1; 0; 1; 120000

## Amendment 5 (2026-12-17): K2 had a victim; a forced check of the clean-up, and N of A2

Written after A1e, M1 and K2, before the runs it registers and before any edit for test 2 is committed. Nothing above
is changed. The edit of test 1 is 61c0d97bf. A1e: 0 failures in 150. M1: caught (the 300 s timeout at line 250).

**K2: 1 victim in 1 135.** Over the 40 runs of the unchanged E1 (all 40 passed), one `rcfd check` (Windows pid 10372)
ended at 12:59:58 with status 1 and nothing on standard error; the other 1 134 ended with status 0. The E1 run in
progress then (the 28th) ended at about 13:00:01 by the sum of the runs' times, so the victim died in the last
seconds of that run, where its clean-up is. Of the 965 distinct pids the victims got, 148 were handed out more than
once in those 17 minutes. The cause proposed in amendment 1 is confirmed on this machine, at 1 in 40 runs of E1, and
the change for test 2 is made as amendment 1 describes it.

K2 finds a victim by chance, so the same 40 runs after the change cannot show much: at 1 in 40, 40 clean runs happen
36 times in 100 without any change (0.975^40). The rule on N would ask for 273 runs of E1, about two hours of three
solver loops on the shared machine; that is not run (rule 7: small checks). A2 stays at the 40 runs amendment 1
gave it and is read as a check that the change breaks nothing, not as the proof. The proof is a forced check, in
which the event that chance brings about in K2 is set up directly:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K3 | scratch test added to a copy of the unchanged `cancel_held_f262.rs` (a `git archive` of this branch in the scratch folder, never committed): its project runs one short run to its end, then the test starts the first `rcfd check` of test 2 itself and writes that process's pid into the list of recorded solver pids, as if Windows had handed a recorded pid to it, and drops the project; 20 runs | the `rcfd check` ends with status 1 in 20 of 20 | amendment 1 (the cause) | 20 of 20 | 1 | code verification |
| A2k | the same scratch test on `cancel_held_f262.rs` with the change, 20 runs | the `rcfd check` ends with status 0 in 20 of 20 | the brief | 20 of 20 | 1 | code verification |
| F2 | after the change: `cancel_held_f262`, `contract_w48a`, `residuals_correctors_w48z` and `runner_w47b` once each as cargo runs them, and the unit test `f03_failed_running_write_kills_the_solver_and_fails_the_run` | the files' tests pass; a failure of a timing test that the change does not touch is listed as a finding | rule 7 | pass | 1 | code verification |

The same change goes into the sweep of `runner_w47b.rs` (`:195` to `:199` before this work) as a second commit on
that file. Committed mutation (rule 16): none; no library code changes, and the mutation of this change is the
unchanged clean-up, which K3 runs.

Size (agent), unchanged: partial; 1; 0; 1; 120000

## Addendum 1: results (2026-12-17)

Written by Claude Fable 5.2 (`claude-fable-5-2`) after the local runs and before the gate; nothing above is changed.
All runs in the release profile; logs and scripts under the scratch folder. Commits: the registration 9b95492cf
(alone); test 3 d67838d7e; amendments 0a11b6f88, 525663ac5, f83a6c9a3, 20af93dd6, 49b9081de, each before the runs it
registers; test 1 61c0d97bf; test 2 7295dfb63, 373100b50, 9504a5ae9, c12d358c7, 936da333c (one per file).

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| R3 | at least 1 failed process of 400, each naming a missing path or file under `f1123/proj` | 177 of 400 failed, all inside the shared folder: 173 in `run()`'s copy and read (`:48` to `:116`; OS errors 3 and 2 not found 81, 32 in use by another process 90, 183 and 5 one each) and 4 at `:264` (T2 reading the cases after another process removed them) | met in count; 92 failures name a sharing violation and not a missing path, the same folder being written by another process | code verification |
| A3 | 0 failures in 800 (eight together) and in 300 (t3, t5, t1 together) | 0 in 800, 0 in 300 | met | code verification |
| F3 | 8 of 8 pass; the committed mutation still fails t3 | 8 of 8; with the patch t3 FAILED | met | code verification |
| R1 | at least 1 failure in 50 | 0 in 50 | **missed** (amendment 1) | code verification |
| R1b, A1b | (amendment 1) | void: the harness did not read the outcome (amendment 3) | not a measurement | code verification |
| R1c | at least 1 failure in 30 with a 1.0 s process list, all at `:266` | 30 of 30, all at `:266` | met | code verification |
| A1c, A1 | 0 failures | 30 of 30 and 100 of 100 failed: the registered 1 000 000 000 steps are refused by the case tree | **missed**; the defective edit was not committed (amendment 3) | code verification |
| R1d | a search, hosted condition (three together on 4 processors) | 3 of 102 failed, all at `:266` (`status 1, OS 0` twice, `status 2, OS 0` once) | reproduced, rate 0.029 (hosted records: 2 of 58) | code verification |
| A1c2 | 0 in 30 with the 1.0 s process list | 0 in 30 | met | code verification |
| A1-2 | 0 in 100 one after the other | 0 in 100 | met | code verification |
| A1d, A1e | 0 in 102 and 0 in 150 in the condition of R1d | 0 in 252 (0.971^252 = 0.0006) | met | code verification |
| M1 | the changed test with the control under `base_config(2)` fails | fails after 304.8 s at the sampler's 300 s timeout (`:250`) | met (caught) | code verification |
| R2a, R2b, R2c | a search | 0 in 100, 0 in 150, 0 in 50 | no failure: the test does not fail by itself | code verification |
| K2 | a search: victims with status 1 and empty standard error | 1 of 1 135 over 40 runs of E1, in the last seconds of an E1 run | cause confirmed | code verification |
| K3 | the `rcfd check` whose pid is in the recorded list ends with status 1, 20 of 20 | 20 of 20 | met | code verification |
| A2k | the same with the changed clean-up: status 0, 20 of 20 | 20 of 20 | met | code verification |
| A2 | 0 victims over 40 runs of E1 with the changed clean-up | 0 of 943 | met (not the proof, amendment 5) | code verification |
| F1, F2 | the four runner test files and the unit test pass | `cancel_held_f262` 1 of 1, `contract_w48a` 2 of 2, `residuals_correctors_w48z` 1 of 1, `runner_w47b` 13 of 13 (1 ignored), `f03_...` 1 of 1 | met | code verification |
| B | `baseline_hashes` passes, file untouched | 3 passed, 1 ignored | met | unchanged default output |
| G | the hosted gate | not yet run when this is written | open | code verification |

Also: `rustfmt --check --edition 2021` on every tracked .rs file of `rcfd-runner` and `rcfd-api`: exit 0. `cargo
clippy -p rcfd-runner -p rcfd-api --all-targets -- -D warnings`: exit 0. `git apply --check` on the 313 tracked
`*.mutation.patch`: 311 apply; `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` and
`crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch` do not (their targets `Canvas.tsx` and
`overset.rs` are not touched by this work: a finding, not fixed here). `python scripts/process_report.py --check`:
one failure, the generated `docs/adr/index.md` is not current (left to the lead, rule 7).

### The causes

1. **S1** (`runner_w47b.rs:266` before this work). The negative control's three runs lived between two samples of
   the OS process list. Fault in the test. Before: 2 of 58 hosted shard runs; here 0 of 50 alone, 3 of 102 in the
   hosted condition, 30 of 30 with a process list that takes 1 s. After: 0 of 100, 0 of 252, 0 of 30.
2. **LS-CLI** (`w49j_warnings.rs:186`). Not a fault of the test or of `rcfd check`: its `rcfd.exe` was killed by
   the clean-up of a runner test running beside it, which kills every recorded solver pid that `sys::pid_alive`
   finds alive by image name (`cancel_held_f262.rs:110`, `contract_w48a.rs:137`, `residuals_correctors_w48z.rs:143`,
   `runner_w47b.rs:195`, `runner.rs:1530`, lines before this work), after Windows had handed a recorded pid to it.
   Before: 1 of 58 hosted shard runs; here 0 of 300 by itself, 1 victim in 40 runs of E1 beside it, 20 of 20
   forced. After: 0 of 20 forced, 0 victims in 40 runs. Any test that starts `rcfd.exe` could be the victim; this
   one is long-lived and so was hit.
3. **F-1123 T3** (`analysis_setup_f1123.rs:109` to `:117`). Every process of the binary removed and rebuilt one
   folder. Fault in the test. Before: 177 of 400 processes forced, 1 hosted. After: 0 of 800 and 0 of 300.

### Edits of existing test files, for the maintainer to approve at merge

Each is its own commit; no assertion, limit or timeout is changed or removed.

- d67838d7e `crates/rcfd-api/tests/analysis_setup_f1123.rs`. Old: `let dir =
  PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1123").join("proj");`. New: the same with
  `.join(format!("proj_{}", std::process::id()))` in place of `.join("proj")`, and one comment line.
- 61c0d97bf `crates/rcfd-runner/tests/runner_w47b.rs`. (a) `sample_concurrency(p, timeout)` keeps its signature and
  now calls the new `sample_concurrency_with(p, timeout, |_, _| {})`, which is its former body with one added
  argument `mut seen: impl FnMut(usize, usize)` and one added line `seen(max_status, max_os);` after `n += 1;`.
  (b) In S1's negative control, old: `for _ in 0..3 { q.submit(long_steps() / 4, 0); }` and `let (st3, os3, _) =
  sample_concurrency(&q, Duration::from_secs(300));`. New: `let held: Vec<String> = (0..3).map(|_|
  q.submit(10_000_000, 0)).collect();` and `let (st3, os3, _) = sample_concurrency_with(&q,
  Duration::from_secs(300), |st, os| { if st == 3 && os > 2 && !cancelled { cancelled = true; for id in &held {
  q.client.cancel(id).unwrap(); } } });` with `let mut cancelled = false;` before it and two comment lines.
- 7295dfb63 `cancel_held_f262.rs`, 373100b50 `contract_w48a.rs`, 9504a5ae9 `residuals_correctors_w48z.rs`,
  c12d358c7 `runner_w47b.rs`: in the `Drop` of the fixture, old: `if sys::pid_alive(p, "rcfd") {`. New: `if
  a_solver_may_live(&self.dir) && sys::pid_alive(p, "rcfd") {`, with the new function `fn a_solver_may_live(dir:
  &Path) -> bool { std::fs::read_dir(dir.join(".rcfd/alive")).map_or(true, |d| d.flatten().any(|e|
  sys::held(&e.path()) != Some(false))) }` and its three comment lines before the `impl Drop`.
- 936da333c `crates/rcfd-runner/src/runner.rs`, unit test `f03_...` only. Old: `if sys::pid_alive(p, "rcfd") {`.
  New: `if sys::held(&dot_dir(&dir).join(ALIVE_DIR).join(&id)) != Some(false) && sys::pid_alive(p, "rcfd") {` and
  one comment line.

No library code is changed.

### Deviations

- R1, A1c and A1 missed their limits and R1b and A1b were void, as amendments 1 and 3 say; each corrected run was
  registered before it was made.
- R2a's closing line was lost to an edit of the loop script while it ran; its 100 rows were complete. The script was
  frozen as a copy for every later run.
- K3 and A2k were first run with the output filtered wrongly (nothing recorded), then once more with the output
  kept; the table has the second. One run of K3's test and one of the changed test 1 were made by hand between
  builds to see that the binaries were the current ones (a stale binary was copied once: cargo names the test
  binary differently when other packages are named in the same command).
- F3's mutation was applied in the worktree and reverted, not on a scratch copy.
- Diagnostics outside the registered runs: the forced `taskkill` of test 2's child (amendment 1), one run of the
  unchanged S1 with its output, one timing of `tasklist`, one debug print of the control's run statuses.
- K2's time of the 28th E1 run is the sum of the runs' durations back from the end of the loop, not a logged time.
- `docs_site` was not run (the links of this record were checked by hand).

### Not proven, and left

- That the hosted failure of test 2 was this kill: no hosted log names the killer. What is shown is the same
  message, the same exit status, E1 ending one second later on the runner, and the kill reproduced here.
- The changed clean-up still goes through the recorded pids by name when a solver of the project does hold its
  liveness file at that moment, and it keeps the name check alone where the platform has no liveness file (Linux).
- Other kills by recorded pid in the runner tests are unchanged: of a run whose status is not terminal
  (`runner_w47b.rs` first loop of `Drop`, `output_w48l.rs:146`, `rcfd-mcp` `runner_stdio_w48l.rs:42`) and
  `runner_wfix.rs:188` and `:228`. `cancel_held_f262.rs:213` to `:217` (E1 itself) reads a recycled pid as "solver
  still alive" and would fail E1; not seen in 80 runs here.
- `sys::pid_alive`, which the product uses where a run has no liveness file, has the weakness its own comment
  names. Not changed.
- S1's main assertions: with a 1 s process list the OS sample of the main part saw 0 in 30 of 30 runs, so
  `os <= 2` held without evidence; the negative control is what shows it, and after this change it is seen on every
  run. `:255` (`st == 2`) did not fail in any run here.
- Test 3 now leaves one folder of about 170 kB per test process under `target/tmp/f1123` (it left one before).

Actual size: partial until G; 5 amendments (1 further registration was expected); 0 heavy runs (longest loops about
17 minutes); 1 question; about 190 000 bytes read.

### Open questions for the maintainer

1. The edits of existing test files listed above (seven commits, five test files and one unit test) need the
   maintainer's approval at merge (rule 2, the brief). Options: (a) approve all; (b) approve tests 1 and 3 and
   leave the clean-up of test 2 out, in which case test 2 and any other test that starts `rcfd.exe` beside a runner
   test keeps failing at about the hosted rate (1 in 58 shard runs seen); (c) none. Recommendation: (a).

### Decision

Before G, by the registered rule as amended: tests 1, 2 and 3 each have a confirmed cause and a clean after run.
The outcome is written after G in a further addendum.

### For the lead: roadmap entries

None: the work has no item, and a proposal of form 1 names one, so no file is written under
`docs/roadmap/proposals/`. Suggested follow-up, for the lead to number if wanted:

> Runner tests end solvers by liveness file, not by pid. Deps: none. Acceptance: no test under `crates/rcfd-runner/tests` or `crates/rcfd-mcp/tests` calls `sys::kill` on a pid read from a record without first showing that process is its own (a held liveness file or a child handle), counted by a scan test; limits handed to the registration.

## Addendum 2: the gate (2026-12-17)

Written after the one registered gate; nothing above is changed.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| G | no failed test; the three tests ran ok | run 50064372455 on f483ef7445641026c5c589a0145d3f3ee716c676, Windows, four shards: success, every shard green; 7 040 tests ok, 0 failed, 1 950 ignored. `runner_w47b::s1_concurrency_never_exceeds_max_runs` ok in 5.8 s (its control printed status 3, OS 3), `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step` ok in 10.8 s, the eight tests of `analysis_setup_f1123` ok, and `cancel_held_f262::e1...`, both tests of `contract_w48a` and `residuals_correctors_w48z::r2...` ok | met | code verification |

One green gate does not measure a rate of 1 in 58 or 2 in 58; the after counts of addendum 1 and the forced checks
do. The branch `gate/flaky-tests-three` is deleted from origin after this is read.

Actual size: done; 5 amendments; 0 heavy runs; 1 question; about 200 000 bytes read.

### Decision

By the registered rule as amended: tests 1, 2 and 3 are each **fixed** (cause confirmed, after run clean, G ran them
ok), and G has no failed test: **done**. The edits of existing test files wait for the maintainer's approval at
merge (the open question of addendum 1).

### Correction to addendum 2 (2026-12-17)

The words "(its control printed status 3, OS 3)" in row G are withdrawn: the gate's artifacts do not keep the output
of a passing test, so the counts the control printed on the runner were not read. That the test passed there means
its assertion `st3 == 3 && os3 > 2` held. Nothing else in the row changes.
