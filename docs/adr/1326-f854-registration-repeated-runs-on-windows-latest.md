# ADR 1326: F-854 registration: the repeated runs of the two wall-clock tests on windows-latest

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f854-windows-repeats.md` ([the brief](briefs/f854-windows-repeats.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f854-windows-repeats`, base d1659c0e4, scratch folder
`E:/projects/cfd/w49i-work/f854-windows-repeats-scratch`.

Size (agent): done; 0; 3; 0; 150000

## What is missing

F-854's acceptance: "a registered number of repeated runs on windows-latest shows how often each fails and whether the cause is the load of
the runner or the code". [ADR 0749](0749-f854-registration-two-wall-clock-limits-measured-so-that-load-alone-does-not-fail-them.md) made these
runs on a desktop (its reading 1), and so did [ADR 0750](0750-f854-registration-i2-times-an-increment-of-a-store-with-spare-capacity.md) for the test that replaced I2. The maintainer's audit answer of
2026-12-22 (third list, 1) sets the item back to partial for that clause alone. The other clauses are met (three gate runs, ADR 0749,
"Result of row G") and are not measured again.

## The tests

| Name here | Test | Limit |
|---|---|---|
| A4-old | `a4_dam_break_with_amg` as it was at 0360c638, the test that failed in the gate | AMG wall time not above CG wall time (ADR 0052 A4) |
| A4-new | the same test as it is now (ADR 0052 amendment 1) | the same |
| I2-old | `f456_i2_storing_an_increment_of_100_samples_at_1e5`, a retired record since ADR 0750, body unchanged, run with `--ignored` | median not above 2 ms (ADR 0353 I2) |
| I2-new | `f854_i2_storing_an_increment_of_100_samples_at_1e5_within_the_capacity` | median not above 2 ms (ADR 0353 amendment 4) |

A4-old is taken from the history by the workflow into the runner's own checkout (`git show`), under another file name; it is not added to
the repository. No test and no limit is changed. The library code is that of the base commit for all four.

## Repeats and loads

As in ADR 0749: **10** runs of A4 and **30** of I2 in every series; each run one process, `<exe> <test> --exact --test-threads=1
--nocapture`, working directory the crate, as the gate starts a test. A run fails if its exit status is not 0. Every series is run once.

ADR 0749 defines its loads for 16 logical processors as one or two processes per processor. With P the number of logical processors
of the runner (`os.cpu_count()`, expected 4):

| Load | Here | ADR 0749 (P = 16) | Used for |
|---|---|---|---|
| L0 | none of mine; the runner as it is | the same | all |
| LS | P spin processes, started 5 s before the test, stopped after it | 16 | all |
| LL | 2 P spin processes started t s after the test's start; t is the median CG wall time of A4-old in the L0 series of the same job, so that the load falls on the AMG run of A4-old | 32, t = 20 s by the same rule | A4 |
| LM | P copy processes (64 MB each, copied without end), started 5 s before the test, stopped after it | 16 | I2 |

The total processor load is sampled before each series (3 samples of `typeperf`), without my load.

## The workflow

`.github/workflows/wall-clock-repeats.yml`, `workflow_dispatch` only, `contents: read`, actions pinned by commit, Rust 1.99.0, no secrets, no
cache, no artifact: the rows are printed in the log and in the job summary as text. Two jobs on `windows-latest`: `a4` runs A4-old and
A4-new, `i2` runs I2-old and I2-new, each pair on one machine. The driver is `scripts/wall_clock_repeats.py`. A failed run of a
test does not turn the job red; a missing run, or a run without its printed line, does. If GitHub refuses the dispatch because the file is not on
the default branch, a push trigger limited to the gate branch gives the workflow a first, skipped run, and is removed before
the registered run, as in ADR 1324.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B-A4 | A4-old: failures of 10 under L0, LS, LL, with both wall times of each run | none (reported) | F-854 acceptance ("shows how often each fails") | L0 0 to 2, LS 0, LL at least 8 (ADR 0749: 0, 0, 10) | n/a | code verification |
| B-I2 | I2-old: failures of 30 under L0, LS, LM, with the median of each run | none (reported) | the same | L0 a few (the gate gave 2.08 and 3.39 ms), LM most (ADR 0749: 0, 0, 30) | n/a | code verification |
| C-A4 | A4-new: failures of 10 under L0, LS, LL | 0 in each series | ADR 0749 C-A4; ADR 0052 A4 | 0; AMG/CG 0.4 to 0.6 | 1.7 | code verification |
| C-I2 | I2-new: failures of 30 under L0, LS, LM | 0 in each series | ADR 0750 C-I2; ADR 0353 I2 | 0; median under 0.1 ms | 20 | code verification |
| E1 | the printed line of A4 without its two wall times, in all 60 runs | one text | ADR 0749 E1 | equal | exact | unchanged default output |
| N | the number of runs made | 60 of A4 and 180 of I2, each with its printed line | ADR 0749's repeats | equal | exact | code verification |

**The cause**, by this rule and for each test: it is the **load** if the old test fails in a loaded series and the new one, which runs the
same library code, does not fail there. It is the **code** if the new test fails in L0. If the old test fails nowhere, the
runs do not show the cause, and that is reported. Anything else is reported with its numbers and no name for the cause.

**Decision rule.** Done if N and E1 hold, C-A4 and C-I2 are met, and the rule above names the load as the cause for both tests. Partial
if a repeat of A4-new or I2-new misses (its run, times and cause are recorded, the limit stays) or if the cause is not shown.
A workflow that stops before a series starts is corrected and listed; it is not a measurement. A complete series is never repeated.

**Cost, estimated**: job `a4` about 90 min (60 runs of 30 to 150 s, and the build), job `i2` about 25 min.

**Not covered**: the gate's own load, three test processes at a time; other runners; the reasons of a slow runner beyond the
loads above. No library file is touched, so `--lib` and `baseline_hashes` are not run.

## Addendum 1: results (2026-12-22)

Run 51086347523 (<https://github.com/c4ss/rcfd/actions/runs/51086347523>), started by `workflow_dispatch` at c88172d01, both jobs on
`windows-latest` (image `windows-2025-vs2026`, P = 4). It is the only run in which a series was started, and every series was run once. As
registered, GitHub first refused the dispatch (404, not on the default branch). Commit 911d66497 gave the workflow a skipped push run (51086193234, no
job ran) and c88172d01 removed the trigger; the file is again that of df2ddd65e.

**A4** (10 runs a series; wall times in s; the late load began at 10.9 s)

| Test | Load | Failed | AMG | CG | AMG/CG |
|---|---|---|---|---|---|
| A4-old | L0 | 0 | 5.0 | 10.8 to 11.1 | 0.45 to 0.46 |
| A4-old | LS | 0 | 8.7 to 11.7 | 15.7 to 20.9 | 0.49 to 0.67 |
| A4-old | LL | **10** | 15.3 to 16.6 | 10.8 to 12.0 | 1.38 to 1.47 |
| A4-new | L0 | 0 | 5.0 to 5.1 | 10.6 | 0.47 to 0.48 |
| A4-new | LS | 0 | 8.6 to 9.0 | 15.3 to 15.7 | 0.55 to 0.58 |
| A4-new | LL | 0 | 8.2 to 8.6 | 15.5 to 16.0 | 0.52 to 0.55 |

**I2** (30 runs a series; ms; the limit is on the median of 200)

| Test | Load | Failed | Median | Maximum of 200 |
|---|---|---|---|---|
| I2-old | L0 | 0 | 1.6194 to 1.6920 | 1.97 to 3.39 |
| I2-old | LS | **29** | 1.9867 to 2.1372 | 15.7 to 31.2 |
| I2-old | LM | **30** | 2.2816 to 2.6364 | 16.2 to 80.6 |
| I2-new | L0 | 0 | 0.0215 to 0.0257 | 0.04 to 0.24 |
| I2-new | LS | 0 | 0.0393 to 0.0470 | 0.06 to 28.8 |
| I2-new | LM | 0 | 0.0383 to 0.0394 | 0.06 to 18.0 |

| Id | Limit | Measured | Met |
|---|---|---|---|
| B-A4 | none | 0, 0, 10 of 10 failed (L0, LS, LL), each at "A4 wall time" | reported |
| B-I2 | none | 0, 29, 30 of 30 failed (L0, LS, LM), each at "above 2 ms" | reported |
| C-A4 | 0 failures in each series | 0, 0, 0 of 10 | yes, smallest margin 1.7 (ratio 0.58) |
| C-I2 | 0 failures in each series | 0, 0, 0 of 30 | yes, smallest margin 43 (0.0470 ms) |
| E1 | one text | one text in all 60 runs | yes |
| N | 60 and 180 runs with their printed line | 60 and 180, none without its line | yes |

**The cause, by the registered rule: the load, for both tests.** Each old test fails in a loaded series and in no run without load, and the new
one, on the same library code, fails nowhere.

- A4-old fails only when the load begins during its second run. A load that lasts through both runs does not fail it.
- I2-old has a margin of only 1.2 on this runner without any load (1.8 to 2.2 on the desktop of ADR 0749). Here a load that only computes is enough
  to fail it, 29 of 30; on the desktop that took a memory load (0 of 30 under LS).

**Estimates that were wrong**: I2-old was expected to fail a few times without load; it did not. It failed under LS, for which only
the desktop's result (0) was at hand.

**What the runs do not show.** The loads are made on purpose. The runner's own load before the series was 1 to 25 percent, and the
failures in the gate happened beside other test processes, which were not reproduced here. All runs were made on two machines on
one day.

**Cost**: 26 min (`a4`) and 17 min (`i2`), side by side. Nothing was uploaded (0 artifacts).

**Before the run** the driver was tried on the desktop with a stand-in program in place of the tests, to check its rows; no test of F-854 was
run there. **Not run**: any local build, `cargo fmt`, clippy or Rust test (no Rust file is changed), `docs_site`.

**Deviations**: none.

Size (agent), actual: done; 0; 1; 0; about 200000

**Decision by the rule: done.** N, E1, C-A4 and C-I2 hold and the load is the cause for both tests. No limit and no test was changed.

## For the lead: roadmap entries

Status proposed: done; the gap of 2026-12-22 is closed. The proposal is `docs/roadmap/proposals/1326-F-854.json`.

> ADR 1326, 2026-12-22, done: the repeated runs are made on windows-latest (run 51086347523, 4 logical processors, the repeats and limits of ADR 0749). A4 as it failed in the gate: 0, 0 and 10 of 10 runs failed without load, under a steady load and under a load that begins during its AMG run; A4 as it is now 0, 0 and 0 (AMG/CG at most 0.58). I2 as it failed: 0, 29 and 30 of 30 failed without load, under a computing load and under a memory load (medians 1.62 to 1.69, 1.99 to 2.14 and 2.28 to 2.64 ms against 2 ms); its replacement of ADR 0750 0, 0 and 0 (at most 0.047 ms). The cause is the load, not the code; no limit and no test changed. The workflow wall-clock-repeats.yml is started by hand only and uploads nothing.
