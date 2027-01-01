# ADR 1804: F-1748 registration: a run whose time stands still ends with a message

Status: **REGISTERED 2026-12-31, written before any code of F-1748 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1748-time-stands-still](briefs/f1748-time-stands-still.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the branch of F-1739 ([ADR 1795](1795-f1739-registration-one-end-for-every-run-whose-moving-mesh-is-pressed-flat.md)), whose field `end_kind` this item uses.

Size (agent): partial; 0; 0; 0; 60000

## What happens today

A closed box of 10 x 1 x 1 cells and length 1, density-based solver, `deformation = "layering"`, the end `xmax` comes in at 1 m/s, `end_time` 1.2 s. Run once with the program of the base branch, on Windows with 2 threads, stopped by hand after 25 s:

| Step | Time |
| --- | --- |
| 1 | 0.01333 |
| 30 | 0.25142 |
| 140 | 0.89877 |
| 390 | 0.8999999999999998 |
| 916570 | 0.8999999999999998 |

**The step goes to zero.** Layering takes away the layers it can and presses the last one. The solver takes the largest stable step, which is proportional to the thickness of that layer and falls with the rising speed of sound. From about step 390 the step is smaller than half the last digit of the time, so `time + dt` is `time`. The piston, whose place follows from the time, stops with it. The step stays positive and finite, every residual is finite and small, and the only end of the run is `time >= end_time`. Nothing else loops: each step is made and is sound.

Layering is one way to get there. The same happens whenever the stable step falls without a limit, for instance when the speed of sound runs away in one cell of a mesh at rest.

## Which solvers

Read in the source:

| Solver | What sets the step | Can it fall to zero |
| --- | --- | --- |
| `compressible`, in time | the largest stable step, without a floor | yes |
| `piso`, `pimple`, with step control | the Courant number or the error, with the floor `solver.min_dt`, by default 0.001 of `solver.dt` | only as far as `solver.min_dt` allows |
| `piso`, `pimple`, gas and two-phase runs with a fixed step | `solver.dt` | no; the time still stands when `solver.dt` is below the last digit of the time |
| steady runs | no time | no |

## Design

One watch in `Simulation::step`, after the step, for every solver that runs in time. It looks only at the time before and after the step. It ends the run in two cases.

- **D1, the time stands still.** The step was made, the run is not at its end, and the time is the same number as before. No later step can change that.
- **D2, the step has collapsed.** In 1000 steps one after the other, each step was shorter than 1e-9 of the longest step of this run and shorter than 1e-9 of the time that is left. At this pace the run needs more than 1e9 steps.
- **D3, the end.** State `failed`, exit code 1, `end_kind = "time_step_collapsed"`. The message names the step, its length, the time, the time that is left, the longest step, and the smallest cell with its place and volume. The results of the last step are written, as for every failed run.

Why D2 needs both shares: a share of the time that is left alone would end sound runs. `end_time = 1e6` with a step of 0.001 s and a limit on the number of steps is in use for "until I stop it", and so are larger numbers. A fixed step never falls below its own longest step. Why 1000 steps: a sudden start may need a few very short steps before the step grows again.

Unchanged: the size of every step, the solution, and every run that reaches its end. Nothing is printed for a run that is not ended.

**Not covered**: loops of the library that do not go through `Simulation` (`CompressibleSolver::advance_to` and the like), which only programs of a user call; a run of a coupled solid, which has a fixed step.

## Checks

New file `crates/rcfd-api/tests/time_stands_still_f1748.rs`; the unit tests of the watch beside it in the source.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| S1 the box above ends as `failed`, 1, `time_step_collapsed`, and its message names step, time, time left and the smallest cell | met, within 5000 steps | D1, D3 | about 500 steps | factor 10 | code verification |
| S2 the same box, the piston stops 1e-11 m before the last plane: the time goes on, and the run ends by D2 | met, within 5000 steps | D2 | about 1500 steps | factor 3 | code verification |
| S3 the watch by itself, given a fixed step of 1e-3 at the time 1e14, where that is below the last digit: it ends the run. No case reaches such a time in a test | met | D1 | met | exact | code verification |
| S4 the watch does not end: a fixed step of 1e-3 with the end at 1e15 over 5000 steps; 999 steps of 1e-12 of the longest and then a longer one; a last step cut short by `end_time` | 3 of 3 | D2 | 3 | exact | code verification |
| S5 control: the box with the piston stopping at half the length ends as `finished`, 0, without `end_kind` and without a warning | met | the text above | met | exact | unchanged default output |

C1: every existing test passes unedited, in the pull request (apart from the lines that ADR 1795 asks for).

Planted fault `time_stands_still_f1748.mutation.patch`: D1 is never true. S1 must fail. It must fail and not hang, so S1 has a limit of 5000 steps.

## Decision rule

**done** when S1 to S5 hold on one hosted run on Windows and one on Linux, C1 holds in the pull request, and the planted fault is caught. Otherwise partial, with the row named.

## Question

A run that never ended now ends as `failed`, 1. No run that reaches its end changes. The two shares and the 1000 steps are constants, not settings. Recommended: yes, as described.

**Answer, 2026-12-31: yes, as recommended.** Taken by the lead under the standing instruction of the maintainer to take the recommended option; the maintainer was not asked about this one.

## Addendum 1: results, 2027-01-01

Run 53055919521 (Windows) and run 53058169554 (Ubuntu 24.04), both with the run-only edits of ADR 1795.

| Check | Windows | Linux |
| --- | --- | --- |
| S1 to S5 | met | met |
| Planted faults caught, with that of F-1739 | 2 of 2 | 2 of 2 |
| All tests of `rcfd-api`, `rcfd-project` and `rcfd-runner` | pass | pass, but for tests that fail on Linux on the main branch too |

The failures on Linux are on the skip list of the main branch, except `b0_a_case_with_enabled_alone_is_as_before` and `q_the_study_family_keeps_the_limits`. Those two are recorded as failures of the main branch on Linux in [ADR 1418](1418-f1343-registration-a-full-gate-on-linux-weekly-and-before-a-release.md), the second with the same 63.7 degrees. No existing test moved because of this item.

**Standing: built and green, not done.** C1 in the pull request is open.

## For the lead: roadmap entries

- F-1748 (ADR 1804): a run in time whose time stands still, or whose step has collapsed, ends as `failed`, 1, with `end_kind = "time_step_collapsed"`; done when the checks of the pull request are green.
