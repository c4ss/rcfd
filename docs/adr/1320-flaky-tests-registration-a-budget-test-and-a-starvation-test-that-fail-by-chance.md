# ADR 1320: flaky tests registration: a budget test and a starvation test that fail by chance

Status: **REGISTERED 2026-12-22, written before any code of this work and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. The task came as a message of the lead, with no
brief file of its own; the method is that of [ADR 1234](1234-flaky-tests-registration-three-tests-that-fail-at-random.md) and its
brief `docs/adr/briefs/flaky-tests-three.md` ([the brief](briefs/flaky-tests-three.md)). It follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `flaky-tests-1222b`, base d9f1af34a, scratch folder
`E:/projects/cfd/w49i-work/flaky-1222b-scratch`. Items: none.

Size (agent): done; 0; 0; 1; 300000

## What is asked, by clause

(a) The cause of each failure, reproduced on purpose; (b) the failure rate before; (c) a corrected test that still catches the
fault it is for, shown by a mutation of the product; (d) the rate after; (e) whether the product can have the fault. No existing
test file is edited here: the corrections are patch files, proved in copies, for the maintainer.

## What was read

`crates/rcfd-runner/tests/runner_w47b.rs` (S1, S4a, S4c, S6, S9 and the helpers), `crates/rcfd-runner/src/runner.rs` (the loop, `schedule`,
`launch`, `tick_active`, `finalize`, `set_terminal`, `shutdown`), `client.rs` (`ensure_runner_pid`), `store.rs` (`append_event`),
`crates/rcfd-project/tests/edit_lock_f755.rs`, `crates/rcfd-project/src/atomic.rs` (`acquire`, the hooks), ADRs 0676, 1234 and 1269, and the
logs of the failures. No external source.

## What the logs say (read before this was written; no test was run)

**S9** (`b10b-runner.log`): `assert_eq!(max_status, 1)` failed with left 0. All assertions before it held, so all three runs that fit
(`fits` and the pair) had been run and ended `finished`: the sampler missed all three.

**S6** (`b10-runner.log`): "S6 moved 0 steps in 300 ms running; paused in 0.194 s at step 2349; 0 steps in 1 s paused".

**S1 of the edit lock** (hosted run 51047163314, `test_hooks.log`): the first assertion, `busy >= 9`, failed with 8. The time limits and the
claim count were not reached; the values printed would have met them. The eight busy trials took 2.001 to 2.064 s. Trials 2 and 3 were
accepted after 409.2 ms (holder cycles 3) and 1576.9 ms (cycles 16).

## Causes proposed, to be tested

**C1, S9.** The status sample and the OS sample are taken by one thread. The first pass reads the statuses (all queued), then calls
`tasklist`; while that call lasts nothing is sampled. A run of 60 steps is `running` in `status.json` for about one or two polls of the
runner (100 ms each). If the call outlasts the three runs, the next pass finds all terminal and the maximum is 0. A second way to the
same message: `ensure_runner` returns only after all have ended. The lead's guess names the second; R1 is to tell them apart.
It follows that the number is no measure of the budget when it is 0, and that a sampler that sees only part of the time could report 1
under a broken budget (R3).

**C2, S6.** The steps are those the runner has copied to `residuals.jsonl`, once in each pass of its loop. A pass that takes over 300 ms, or
a solver that gets no processor for that long, gives 0. The window is a time, not an event.

**C3, S1 of the edit lock.** The delay before each attempt returns in the first 50 ms of a hold, or *after 150 ms in any case*. The
holder frees the lock and takes it again; if it is stalled between the two, or its removal of the file is slow, the 150 ms run out
while the lock is free or about to be, and the attempt takes it. Arithmetic on trial 3: the 16th release is at about 1600 ms after the
holder's start, the delay that began 50 ms into that hold ends at about 1700 ms, that is 1550 ms after the call began (it began at
150 ms); 1576.9 ms was measured. Trial 2: the same sum gives 250 ms for the first end of the delay and 400 ms for the second; 409.2 ms
was measured, so there the lock was still present at the first end. In an undisturbed trial the delay never reaches its end. A second way: the
waiter itself is stalled between the return of the delay and its attempt.

**C4, S4c.** As decision 9 for S4a: nothing keeps the solver from ending before the test looks for it.

## Corrections (patch files under `docs/investigations/adr-1320/`)

**P1, S9.** The number that must be 1 is taken from the runner's event log: each launched run is the interval from its `launched` event to its
terminal state event (written in that order by one process, in nanoseconds), and the maximum is the most intervals that hold at the
start of one. Under a right budget the terminal event of one run is written before the launch of the next. Under a broken one both
are launched in one call of `schedule`, and an end is seen at the earliest one poll later. The sampler stays, as an upper limit
(`max_status <= 1`), which it can only break rightly. The assertion and its text stay.

**P2, S6.** The fixed 300 ms become a wait, of at most 10 s, until a further step is recorded.

**P3, S4c.** Decision 9's change: pause before the shutdown, resume after the next runner is up.

**P4, S1 of the edit lock.** The order is forced from both sides. The delay marks an attempt as under way when it returns in a hold's
first 50 ms, and the holder does not release while one is; the delay has no way out by time except a panic after 30 s that names the stall. So
every attempt meets a held lock, whatever the machine does. That must not become a lock that is simply held: the test also requires
at least 7 releases in each busy trial. Derivation: the wait is counted in steps of at most 100 ms and ends at 2 s; within one hold the
counted steps are at most the first (100), those inside the window (50) and the last (100), so 2 s need at least 8 holds and 7 releases. All
limits of ADR 0676 stay. S2 uses the same helpers and must still pass.

## Conditions

Scratch copies of the tree with their own target folder. `rcfd.exe`, which is not under test, is copied from the lead's build of the
same main (`lead-batch10-target`), not built. **L**, the made load: the test processes and 8 busy loops confined to 2 logical processors, four
tests at once, at most 2 minutes for one row. A stall is made with a sleep in the scratch copy of the test, never in the product.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R0 | b | the outcomes of the four tests in every hosted gate whose artifact still exists | a count | the task | few | 1 | code verification |
| R1 | a, b | S9 unchanged but for time marks, 40 runs in L | a count; each failure's marks say which call spanned the runs | the task | some failures | 1 | code verification |
| R2 | a | S9 with its first OS look held until all runs are terminal, 5 runs | 5 of 5 fail with left 0 | the task (forced order) | 5 | 1 | code verification |
| R3 | e | product without the memory budget (M1), S9 with the OS look held until two of the three runs are terminal, 5 runs | a count of false passes | the task | unknown | 1 | code verification |
| A1 | c, d | P1 in the conditions of R1 (40) and R2 (5) | 0 failures | the task | 0 | 1 | code verification |
| M1 | c | P1 on the product without `used_m + mem > mem_budget_mb`, free (5) and with R3's hold (5) | 10 of 10 fail with left 2 | the task | 10 | 1 | code verification |
| R4 | a | S6 with the runner's `poll_ms` at 1000, 5 runs | 5 of 5 fail at the negative control | the task (forced) | 5 | 1 | code verification |
| A4 | c, d | P2 in the condition of R4 (5) and in L (12) | 0 failures | the task | 0 | 1 | code verification |
| M4 | c | P2 on a product that reports `paused` without telling the solver, 1 run; and P2 with the pause put before the wait for a further step, 1 run | each fails, the second at the negative control | the task | fail | 1 | code verification |
| R5 | a | S4c with 5 s of sleep after the shutdown, 3 runs | 3 of 3 fail at "shutdown stopped the solver" | the task; ADR 1269 A2 | 3 | 1 | code verification |
| A5 | c, d | P3 in the condition of R5 (3) and in L (12) | 0 failures | the task | 0 | 1 | code verification |
| M5 | c | P3 on a product whose shutdown kills its solvers, 1 run | fails at that assertion | the task | fails | 1 | code verification |
| R6 | a, b | S1 of the edit lock with route marks, 12 runs in L (120 trials) | a count; every accepted trial's marks name its route | the task | some | 1 | code verification |
| R7 | a | S1 with the holder stalled once for 250 ms between release and take, 1 run | 10 of 10 trials accepted, so the test fails at `busy >= 9` | the task (forced order) | 10 | 1 | code verification |
| A6 | c, d | P4 in the conditions of R6 (12 runs) and R7 (1), and with a stall of 0 to 200 ms after the delay's return in each attempt (1) | 0 failures; every trial busy | the task | 0 | 1 | code verification |
| M6 | c | P4 on a product that ignores `claim_off`; on one that never makes or respects a claim; on one that does not call `before_attempt` | S1, S2, S1 fail, in that order | ADR 0676 M5, M1, M6 | fail | 1 | code verification |
| K | c | all of `runner_w47b` and `edit_lock_f755` once with P1 to P4 | all pass | rule 7 | pass | 1 | code verification |
| G | c | each patch applies alone to d9f1af34a and all four together; every tracked `*.mutation.patch` applies before and after them; the committed one fails its command | holds | rule 16 | holds | 1 | code verification |

The committed mutation is M1's: `crates/rcfd-runner/tests/runner_w47b.mutation.patch`, which the unedited S9 must fail as well.

## Decision rule

A test has its cause proved when its forced row gives the recorded assertion and, where the loaded row failed too, the marks show the
same route. If L gives no failure, that is said and the rate before is the hosted and logged count. A correction is offered when its A
and M rows are met. The work is done when that holds for S9 and S1; S6 and S4c are reported by the same rule. No row is run
again to better its result.

## Not covered

The other time limits of these files (S3, S4b, the 2 s of S6 and S4c, S2's 1 s). Linux: the runs are on Windows 11; the hosted failure was on
Windows. No roadmap entry and no proposal file, since the work has no item. No hosted gate (the lead's word).

## Amendment 1 (2026-12-22): P2 is not good enough; P2b

Written after rows R1, R2, A1, R4, A4, M4 (its second part), R5, A5, R6, R7 and A6, before the mutated products were built and before any
run of P2b. Nothing above is changed.

**A4 missed its limit.** With `poll_ms` at 1000, P2 failed 5 of 5: four times `pause` was refused because the run "is already finished", once
the pause came as the run ended. In L it failed 0 of 12. Diagnosis: the wait for a further step costs one more pass of the runner, and nothing keeps the
solver from ending meanwhile. P2 exchanged one chance failure for another and is withdrawn.

**P2b.** The look at a running solver moves behind the resume. The pause is asked for at once when step m / 5 is seen, so the run has more
room than in the test as it stands; after the resume the test waits, at most 60 s, until a further step is recorded. That wait cannot come
too late, since the steps after the pause stay recorded when the run has ended. The control still says that the run moves when it is not paused.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A4b | c, d | P2b in the condition of R4 (5 runs) and in L (12) | 0 failures | the task | 0 | 1 | code verification |
| M4b | c | P2b on the product of M4, 1 run; P2b without the resume, 1 run | each fails, the second at the negative control | the task | fail | 1 | code verification |

They replace A4 and M4. K and G use P2b.

## Addendum 1 (2026-12-22): results

| Id | Limit | Measured | Met |
|---|---|---|---|
| R0 | a count | S1 of the edit lock: 1 failure in 171 hosted runs, this one; S2: 0 in 171. S9: 0 in 180. S6: 0 in 180. S4c: 0 in 180. In the logs kept on this machine: S9 1 of 18, S6 1 of 18, S4c 0 of 18 | yes |
| R1 | a count | **0 of 40** failed in L | yes, but no failure to read |
| R2 | 5 of 5 fail with left 0 | 5 of 5, the recorded assertion and values | yes |
| R3 | a count | **4 of 5 passed on a product without a memory budget** (maximum 1); the fifth failed with 0 | yes |
| A1 | 0 failures | 0 of 40 in L, 0 of 5 with the look held | yes |
| M1 | 10 of 10 fail with left 2 | 10 of 10 | yes |
| R4 | 5 of 5 fail at the control | 5 of 5 | yes |
| A4 | 0 failures | P2: 5 of 5 failed at `poll_ms` 1000, 0 of 12 in L | **no** (amendment 1) |
| M4 | each fails | the second part failed at the control; the first was not run with P2 | in part (replaced by M4b) |
| A4b | 0 failures | P2b: 0 of 5 and 0 of 12 | yes |
| M4b | each fails | the product that holds nothing: "steps while paused", 7133 against 2369; no resume: the control | yes |
| R5 | 3 of 3 fail | 3 of 3, "shutdown stopped the solver" | yes |
| A5 | 0 failures | 0 of 3 and 0 of 12 | yes |
| M5 | fails at that assertion | it did | yes |
| R6 | a count; each accepted trial's route | **2 of 12 tests failed** (8 of 10 busy each); 5 of 120 trials accepted, all 5 by the delay's end by time with the holder between two holds | yes |
| R7 | 10 of 10 accepted | 10 of 10 | yes |
| A6 | 0 failures, every trial busy | 0 of 12, 0 of 1, 0 of 1; 140 of 140 trials busy; the least number of holder cycles 20 | yes |
| M6 | S1, S2, S1 fail | 0 of 10 busy; 0 of 10 accepted in time; 6 of 10 busy | yes |
| K | all pass | `edit_lock_f755` 7 of 7; `runner_w47b` 12 passed, **S4a failed** | **no** |
| G | holds | each patch applies alone and all together, and also on eab1db86d; 409 of 409 mutation patches before and after; the committed one fails the unedited S9 with left 2 | yes |

### What it says

**S9.** The cause is the test: its number is a sample, and the sampler does not look while it waits for the process list. A held look gives the
recorded failure. L did not (the load slowed the runs as much as the look), so the look of the recorded failure is not itself shown, nor
told apart from a late return of `ensure_runner`; that would leave the sampler blind in the same way and P1 does not depend on either. The
budget code was not at fault in the recorded failure (0, not 2). The greater defect is R3: a sampler that is blind for part of the time **passes
a broken budget**. The product can have the fault, and the test as it stands can miss it.

**S1 of the edit lock.** The cause is the test's delay, whose end after 150 ms lets the attempt through while the holder is stalled. All five
accepted trials show that route; no sign of the second way (a stalled waiter) was seen. The failure cannot be a fault of the shipped lock: the
test switches the claim off, which only the feature `test-hooks` can do. The shipped side is S2, which has not failed.

**S6.** A runner that does not look for 300 ms gives the recorded line. **S4c** has S4a's weakness, reproduced; no recorded failure.

**K.** S4a failed at "the solver died with the runner". None of the patches touches it. The base d9f1af34a does not hold decision 9's edit
of S4a, which is in eab1db86d. After K the whole binary was run six times more to read the message (a diagnosis, not a second K): S4a
failed twice at that assertion. **S1 of `runner_w47b` failed twice, at "the queue never filled both slots" (left 1)**: the same blind
sampler as S9, on the assertion that ADR 1234 left because it had no recorded failure. S9, S6 and S4c passed in all seven runs.

### Deviations and what was not run

- The first start of the rows found no executable (a wrong path) and ran no test. The scripts and logs are in the scratch folder.
- The L rows took up to 265 s, not 2 minutes; the load was confined to 2 of 16 logical processors.
- `rcfd.exe` was copied, not built. `docs_site` was not run (the lead allowed builds of two crates only); the links here were checked by hand.
- `cargo clippy -D warnings` and `rustfmt --check` on the corrected test files: clean. No `.rs` file is changed on the branch.

Actual size: done; 0; 0; 2; about 300000 (an estimate).

### Decision

S9 and S1 of the edit lock meet the rule: cause reproduced, corrections offered. S6 (with P2b) and S4c likewise. K missed because of S4a, whose
correction is already approved but not in this base. The work is **done** by the rule; nothing takes effect until the patches are approved.

## Open questions for the maintainer

1. May the four patches of `docs/investigations/adr-1320/` be applied to the existing tests `runner_w47b.rs` (S9, S6, S4c) and
   `edit_lock_f755.rs` (S1 and its helpers)? Each applies alone. (a) all four; (b) only S9 and S1; (c) none. Recommended: (a).
2. S1 of `runner_w47b` can fail at "the queue never filled both slots". (a) a small further patch that takes that number from the event log as P1
   does, registered on its own; (b) leave it. Recommended: (a).

## Addendum 2 (2026-12-22): registration of a fifth patch, S1 of `runner_w47b`, before its code and its runs

The lead took question 2 as (a) and passes the four patches to the maintainer. This registers the change of S1; as before it is a patch, proved in a copy, applied nowhere.

**Cause proposed.** S1 failed twice in the runs after K at `assert_eq!(st, 2)`, "the queue never filled both slots", left 1. As in S9 the number is a sample, and the sampler is blind while it waits for the process
list: two runs that overlapped only in that time are not seen together.

**P5.** The number that must be 2 is `max_launched_together` of the five runs, from the event log. It is exact for both sides, so it also must not exceed 2. The sampled maxima stay as upper limits (`<= 2`), and the negative control with three runs, which shows
that the sampler sees an over-subscription, stays as ADR 1234 left it. P5 needs P1's helper: the patch is made on P1 and applies after it.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R8 | a | the unchanged S1 with its first OS look held until four of the five runs have ended, 5 runs | 5 of 5 fail with left 1 | the lead's word (question 2); C1 | 5 | 1 | code verification |
| A8 | c, d | P5 in the condition of R8 (5 runs) and in L (12 runs) | 0 failures | the task | 0 | 1 | code verification |
| R9 | b | the unchanged S1 in L, 12 runs | a count | the task | some | 1 | code verification |
| M8 | c | P5 on a product that allows one run more than `max_runs`, and on one that allows one less, 1 run each | each fails, with 3 and 1 | the task | fail | 1 | code verification |
| G8 | c | the patch applies after P1's, and after all four; rustfmt and clippy clean | holds | rule 16 | holds | 1 | code verification |

Decision: offered when R8, A8, M8 and G8 are met.

## Addendum 3 (2026-12-22): results of addendum 2

| Id | Limit | Measured | Met |
|---|---|---|---|
| R8 | 5 of 5 fail with left 1 | 5 of 5, the recorded assertion and value | yes |
| R9 | a count | 0 of 12 in L | yes, but no failure to read |
| A8 | 0 failures | 0 of 5 with the look held (the log says 2 together where the sampler saw 1), 0 of 12 in L | yes |
| M8 | each fails, with 3 and 1 | one slot more: 3 together, "over-subscribed"; one less: 1 together, "did not fill the two slots" | yes |
| G8 | holds | the patch applies after P1 and after all four; 409 of 409 mutation patches still apply; rustfmt and clippy clean | yes |

The cause is the one proposed, forced; the two failures seen after K are not themselves traced. The fault is the test's: the event log of a right runner says 2. The fifth patch,
`docs/investigations/adr-1320/runner_w47b_s1_after_s9.patch`, is **offered** by the rule. It needs `runner_w47b_s9.patch` before it. Nothing is applied.

## Addendum 4 (2026-12-23): the five patches are applied

Approved: the maintainer's answer of 2026-12-23, item 2 (as the lead's list of that day records it). All five patches of `docs/investigations/adr-1320/` are applied unchanged, in the order S9, S6, S4c, S1 of
`runner_w47b`, and S1 of the edit lock, in commit 629c9bfd5. The five tests then ran 20 times each, release, on the shared machine under load with four busy
loops beside it: 0 of 100 failed. The two whole files passed before that, `runner_w47b` with `runner_wfix` 19 of 19 and `edit_lock_f755` 7 of 7.

Question 1 is answered with (a); question 2 was taken as (a) in addendum 2. The work is **done** by the rule.
