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
