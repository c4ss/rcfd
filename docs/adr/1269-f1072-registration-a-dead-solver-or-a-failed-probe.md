# ADR 1269: F-1072 registration: the intermittent failure of `s4a`: a solver that had ended, or a probe that failed

Status: **REGISTERED 2026-12-21, written before any code of this diagnosis and before any run of its checks.** Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It is a follow-up of a miss (rule 13) of
F-1072, whose brief is `docs/adr/briefs/f1072-motion-history.md` ([the brief](briefs/f1072-motion-history.md)), asked for
by the lead's message of 2026-12-21, and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)),
version 7. Branch `f1072-motion-history` at 9e38c85d7, scratch folder
`E:/projects/cfd/w49i-work/f1072-motion-history-scratch`.

Size (agent): partial; 0; 0; 1; 150000

## The question

Row X of ADR 1260 missed: `runner_w47b::s4a_killed_runner_is_recovered_without_loss_or_duplicates` failed at "the solver
died with the runner" (line 378), which is `sys::pid_alive(solver, "rcfd") == false` after the runner was killed. It fails
with the base's runner code too. Two causes are possible:

- **A.** The solver had finished by itself: the run has 4000 steps on a 12 x 12 mesh, 0.6 to 0.8 s here. A fault of the
  test's set-up.
- **B.** The solver was alive and the probe was wrong. A product defect of `pid_alive`.

## What was read, and seen beforehand

`crates/rcfd-runner/src/sys.rs` whole, `runner.rs` (adoption, `tick_active`), `runner_w47b.rs` (its helpers, S3, S4), ADR
0229 D3 with I1 to I3, ADR 1234, `live_canvases` in `crates/rcfd-workspace/src/view.rs`. `pid_alive` on Windows runs
`tasklist /FI "PID eq <pid>" /FO CSV /NH` with stderr discarded and looks for the pid's line in stdout. It answers `false`
when the command cannot start, and it does not look at the exit status or at an empty output. Run by hand before this
record: a pid that does not exist gives exit 0 and `INFO: No tasks are running which match the specified criteria.` on
stdout; a live pid gives exit 0 and its line; a filter that is refused gives exit 1, an empty stdout and the error on
stderr. So on Windows a real "gone" is exit 0 with a stdout that is not empty, and can be told from a failed query.

### Every caller of `pid_alive` in the product, and what a false "dead" does

| Caller | On a false "dead" |
| --- | --- |
| `Runner::tick_active` (`runner.rs` 1069, through `Runner::probe`) | asked only when `sys::held` gives no answer: an adopted run without a liveness file. On Windows every launched solver holds one (ADR 0229 D3), so there the probe decides only for a run whose file could not be made or asked. Two misses in a row finalise the run `failed` while its solver lives: the run is lost |
| `live_canvases` (`view.rs` 1344) | one miss removes the registry file of a live canvas for good and leaves it out of the count |
| `lock_held`, Unix only (`sys.rs` 393) | a live runner's lock reads as free: a client starts another runner |
| `unix_takeover`, Unix only (`sys.rs` 345) | one miss removes a live runner's lock: two runners in one project |

On Windows `lock_held` and `acquire_lock` do not use it. In the tests it is used to assert or wait for life or death, and
in the clean-up. From reading alone, then, the lead's fear (a live adopted run marked failed) is closed on Windows for a run
with a liveness file, and open without one; B2 checks the first half.

## The diagnosis

A new test file `crates/rcfd-runner/tests/probe_f1072.rs`. It uses the solver's liveness file as the independent look at
the process: the solver alone holds it, for exactly as long as it lives, and asking it starts no process (ADR 0229 D3).

**D, bounded repeats** (an ignored record): the steps of `s4a` up to its assertion, its case, its settings and its waits;
then, in place of the assertion: the liveness file's answer; the same `tasklist` command as `probe_cmd`, its exit
status, stdout, stderr and duration, read by the rule of `pid_alive`; the liveness file's answer again; whether
`solver-status.jsonl` has its finish event and when that file was last written, against the start of the probe. Then it
waits for the solver's end and records the margin: the time from the start of the probe to the finish event. Five batches
of 20 trials, one after the other, no load added. A trial whose probe reads "dead" is classed:
**A** when the liveness file was free after the probe, the finish event is there and the probe's command succeeded with
an output; **B** when the file was still held after the probe; **C** anything else.

**On demand.** A1: the same steps with the runner's kill followed by a wait until the liveness file is free. A2: a scratch
copy of the unedited `runner_w47b.rs` with a 3 s sleep before the assertion of line 378. B1: `pid_alive` in a process whose
`tasklist` fails. The seam needs no product code: on Windows std looks for a program first in the folder of the calling
executable, so the test copies itself into a new folder beside a `tasklist.exe` that is a copy of another program, which
refuses the arguments and exits not 0, and runs the copy on the pid of a live process. B2: the recovery of `s4a` with a
copy of `rcfd-runner` started in such a folder.

## The correction, if B1 shows the defect

`sys::pid_alive` keeps its signature. The query is read by one function into alive, gone or no answer; **no answer reads as
alive**, so a caller never takes a failed query for a death, and asks again at its next turn.

- Windows: alive: exit 0 and the pid's line. Gone: exit 0, stdout not empty, no such line. No answer: everything else.
- Unix: `ps` exits 1 both for a pid that is not there and for an error, and a system without `ps` fails always. Only what
  is not ambiguous changes: a query that could not start for another reason than "not found", or that was ended by a
  signal, is no answer. Every exit status, and a missing `ps`, keep today's reading.

For a process that is gone, nothing changes. A visible effect exists only where `tasklist` fails at every try: an adopted
run without a liveness file then stays `running` until the query works, where it was marked `failed`. That is what
the lead asked for ("a probe that failed is not taken for a dead process") and is not treated as an open choice. What to do
on a Unix system whose `ps` is missing or refuses `-p` is a choice with visible effects and stays open.

## Checks

"Lead" is the lead's message of 2026-12-21, which sets the acceptance of this follow-up.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| D 5 batches of 20 trials, present code | a search: every "dead" classed A, B or C with its record; the margins given | the lead, points 1 and 2 | 0 to 10 failures | none | code verification |
| A1 a solver that has ended: exit 0, an output without its pid, a finish event, the file free; `pid_alive` false | as stated | the lead, point 1 | as stated | exact | code verification |
| A2 scratch copy of the unedited `s4a` with the 3 s sleep, 3 runs | 3 of 3 fail at the assertion of line 378 | the lead, point 1 (a check that fails on demand) | 3 | exact | code verification |
| B0 B1's test on the present code | fails: `pid_alive` is false for a live process | the lead, point 1 | fails | exact | code verification |
| B1 the failing query on a live process, after the correction; controls in the same test: with the real `tasklist` a live process is alive and one that has ended is gone | alive; alive; gone | the lead, point 3 | as stated | exact | code verification |
| B2 the recovery of `s4a` under a runner whose `tasklist` always fails | the live run is adopted and ends `finished` | the lead, point 1 | as stated on both codes | exact | code verification |
| V a table of outputs through the reading function: could not start, exit not 0, empty output, `INFO` line, own line, another program's line | no answer, no answer, no answer, gone, alive, gone | the design above | as stated | exact | code verification |
| K after the correction, once each: `cancel_held_f262`, `contract_w48a`, `gone_f997`, `handles_f997`, `native_start_w48i`, `no_window_scan`, `output_w48l`, `residuals_correctors_w48z`, `runner_wfix`, `start_f997`, `started_by_qrl2`, `zombie_w48i` (rcfd-runner), `canvas_view_f976` (rcfd-mcp) | pass | rule 7; the lead, point 3 | pass | exact | unchanged default output |
| X2 after the correction, one run of every row of ADR 1260: M1 to Q1 with T1b, BH, and X with all its files, `s4b` and its 2.5 s among them | every row met by its limit in ADR 1260 | the lead, point 5; ADR 1260; ADR 0123 S4b | met, `s4a` in doubt | exact | unchanged default output |
| E if A is a cause: the proposed edit of `s4a` on a scratch copy, 50 runs, and 3 runs with the sleep of A2 | 0 of 53 fail | the lead, point 4 | 0 | exact | code verification |

**The edit tried in E.** The first run is held with `client.pause` once it is running and until the new runner is up, then
resumed, so that it cannot end before the test looks; every assertion stays (as ADR 1234 did for S1). `runner_w47b.rs`
itself is not edited: that needs the maintainer.

### Mutations (rule 16)

- MP1 no answer reads as gone: B1 expected. Committed as `crates/rcfd-runner/tests/probe_f1072.mutation.patch`.
- MP2 an output without the pid's line is no answer: A1 and V expected.
- MP3 the exit status is not looked at and an empty output is gone: B1 and V expected.

## Decision rule

- **B is a real defect** when B0 fails as stated. It is then corrected; the correction stands when A1, B1, B2, V and K are met.
- **The cause of the failures** is A when D has at least one failure and all are of class A; B when all are of class B; both
  when both occur. With no failure, or one of class C, the cause of the recorded failures is **not proven**, whatever A2
  and B1 show can happen, and the report says so.
- **F-1072** is done when X2 is met in its one run and A is not left standing as a cause; partial otherwise. A is left
  standing when D shows it, or when A2 fails on demand as stated and the test is unedited: the item then waits for the
  maintainer's word on the edit, also if X2 passes.

## What is not covered

The Unix branch is compiled and run by no check here (this machine and the hosted gate asked for are Windows). A pid
given to another process of the same name (ADR 0143's note). `s4c`, which has the same assertion after the same run
length. The retry of `sys::kill`.

## Addendum 1: results (2026-12-21)

Release profile, Windows. Each registered run was made once.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| D | a search | **0 "dead" in 100 trials**; not reproduced | a record |
| A1 | as stated | exit 0, the `INFO` line, a finish event (`elapsed_s` 0.654), the file free, `pid_alive` false | yes |
| A2 | 3 of 3 fail at the assertion | 3 of 3, "the solver died with the runner" | yes |
| B0 | fails | failed: a live process read as dead; controls (true, false) | yes |
| B1 | alive; alive; gone | alive; alive; gone | yes |
| B2 | adopted and finished, both codes | held through five probe periods, then `finished`, on both codes | yes |
| V | eight outputs (six rows) | as stated | yes |
| K | pass | 13 files of rcfd-runner (`probe_f1072` among them) and `canvas_view_f976`, 0 failed | yes |
| X2 | every row of ADR 1260 | 0 failed; `runner_w47b` 13 passed, 1 ignored; `baseline_hashes` 3 passed, 1 ignored | yes |
| E | 0 of 53 fail | 0 of 50, and 0 of 3 with the sleep | yes |

**The margins of D** (least, median, largest): the runner's kill and its lock 0.136, 0.156, 0.226 s; the probe 0.115,
0.138, 0.189 s; the solver's finish after the start of the probe 0.228, 0.268, 0.380 s. The solver is thus within about
0.13 s (medians) of ending when the probe returns. A slowdown of `taskkill` or `tasklist` by that much, without the same
slowdown of the solver, gives the recorded failure.

**Mutations.** MP1 is caught by B1; MP2 by A1 and V, and by B1's control; MP3 by B1 and V.

### What is concluded

- **B is a real defect of `pid_alive`** (B0) and is corrected in `crates/rcfd-runner/src/sys.rs`: a query that failed is no
  answer and reads as alive. On Windows it did not lose a run that holds its liveness file (B2, on the code before the
  correction too). It could end an adopted run without such a file, and remove a live canvas's registry file; these two
  are from reading the callers and were not run.
- **A can happen and has the recorded message** (A1, A2), and D's margins make it likely.
- **The cause of the recorded failures is not proven**: D had no failure to class. The correction would also turn a
  failure by B into a pass, so a failure of `s4a` from now on points to A.

### The edit proposed for `runner_w47b.rs` (not made)

In `s4a_killed_runner_is_recovered_without_loss_or_duplicates`, four lines added, none changed or removed:

```diff
         s.state == RunState::Running && s.step >= 5
     });
+    // ADR 1269: held between two steps until the new runner is up, so that it cannot end before the test looks
+    p.client.pause(&ids[0]).unwrap();
+    p.wait_state(&ids[0], Duration::from_secs(60), |s| s.state == RunState::Paused);
     let old = p.runner_pid();
@@
         "runner.json still names the killed runner {old}"
     );
+    p.client.resume(&ids[0]).unwrap();
     for id in &ids {
```

What changes in the test's meaning: the solver that is adopted is a held one. Every assertion stays, the count of 4000
residual steps among them. `s4c` has the same assertion after the same run length and the same weakness; no edit of it was
tried.

### Deviations

- After B1, V and the mutations had passed, clippy refused one method as newer than the supported Rust version; the
  expression was replaced by one of the same meaning, the mutations were run again, and K (with B1 and V) and X2 ran on
  the final code.
- The Unix reading function was compiled and run on four outputs as a program of its own on this machine. The crate was
  not compiled for Unix.

Actual size: partial; 0; 0; 2; about 200000 (an estimate).

### Decision

X2 is met in its one run. A2 fails on demand and the test is unedited, so A is left standing: **F-1072 stays partial** and
waits for the maintainer's word on the edit.

## Open questions for the maintainer

1. May `s4a` in `runner_w47b.rs` be edited as above? (a) yes; (b) no, and F-1072 is judged with the test as it is.
   Recommended: (a).
2. On a Unix system without `ps`, or whose `ps` refuses `-p`, every process reads as gone, as before: a live runner's lock
   can be taken over. (a) leave it; (b) read `/proc/<pid>/stat` on Linux when `ps` gives no answer; (c) read it as no
   answer, so that a stale lock then blocks a runner until it is removed by hand. Recommended: (b), as an item of its own.

## For the lead: roadmap entries

Status proposed: partial.

> ADR 1269, 2026-12-21, partial (with ADR 1260): a run with motions writes motions/<name>.csv and motions/summary.json, read_metrics returns the summary under the key motions, and rcfd_api::motion_outcomes classifies spin-up, balance, overspeed, runaway and oscillation by fixed rules, each firing on its own synthetic history and on no other; every row of ADR 1260 is met in one run after ADR 1269 corrected sys::pid_alive, which read a failed process query as a dead process; the intermittent failure of s4a in runner_w47b did not recur in 100 trials, and its set-up can fail on demand because the solver may end before the test looks.

> Gap: every clause of the acceptance is met; what is open is the maintainer's word on a four-line edit of the existing test s4a in runner_w47b (ADR 1269), whose solver can end by itself before the test looks for it; the edit passed 53 of 53 runs on a scratch copy.
