# ADR 1725: F-1644 registration: a gas run in time with a loose inner tolerance says so

Status: **DONE 2026-12-28, every check holds; registered before any code of F-1644 was committed.** A prototype was measured first; what it showed is marked as measured below.

Brief: [f1644-loose-inner-tolerance.md](briefs/f1644-loose-inner-tolerance.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. The branch
stands on that of F-1623 and F-1624.

Size (agent): done; 0; 0; 0; 140000

## Fault

A time step of the variable-density solver ends its inner iterations when the change between two of them is below `fluid.inner_tolerance` times the
largest temperature, pressure or speed of sound. A short step changes the gas by far less than that, so the loop stops with part of the step's change
missing, in every step. Couette flow with viscous heating (case of `kept_in_time_f1623.rs`, `convective_diagonal = "net"`, `compressible`),
error of the largest temperature rise against a tolerance of 1e-11. No run said anything:

| `inner_tolerance` | 1e-5 | 1e-6 | 1e-7 | 1e-8 (default) | 1e-9 |
|---|---|---|---|---|---|
| 200 steps of 0.005 s | -5.1 % | -0.88 % | -0.075 % | -0.006 % | -0.001 % |
| 200 steps of 5e-4 s | -30 % | -8.6 % | -0.67 % | -0.061 % | -0.009 % |
| 400 steps of 5e-5 s | -34 % | -34 % | **-10 %** | **-0.87 %** | -0.077 % |

The shorter the step, the tighter the tolerance has to be. `low_mach` gives the same to a hundredth.

## Do other loops have it?

Read in the code, and measured with an existing program where the user can loosen something: a lid-driven box of 16 x 16 cells, `nu = 0.01`, 20 steps of 0.02 s, `bdf2`.
The error is the largest of a speed at a point and the temperature, scalar or k, against `outer_tolerance = 1e-8`.

| Loop | What ends it | Measured | The same hole? |
|---|---|---|---|
| `pimple`, constant density | a fixed `n_outer`, or `outer_tolerance`, a fraction of the **step's own** pressure change (ADR 1388) | 3 iterations: 5e-5; `outer_tolerance` 0.5: 4e-4, 1e-2: 5e-5 | **no** |
| `piso`, constant density | no loop | 9e-4 with buoyancy, the splitting error | no |
| temperature, with buoyancy | one linear solve a step, relative to its own start; coupled to the flow once a step | below 3e-9 at the point, speed as above | no |
| passive scalar | the same | 1e-5 with `piso`, 6e-6 with `outer_tolerance` 0.5 | no |
| `k_omega_sst` | one sweep an outer iteration, no tolerance | k: 1.3e-3 with 3 iterations, 2e-4 with 0.5, 4e-4 with 1e-2 | no |
| `compressible` | explicit; there are no inner iterations | not run | no |
| VOF, overset | a fixed count | not run | no |
| rigid-body, FSI and torque coupling | a fraction of the present force or torque, or of a scale the user gives | not run | only through a scale set too large |
| melting | the residual of the step at 1e-12 | not run | no |
| **linear pressure solve, `solver.pressure_abs_tol`** | an absolute residual, if the user sets it; the built-in 1e-14 is harmless | `piso`, 1e-4: **1.5 %, 4.0 %** with buoyancy; 1e-6: 0.03 %, 0.2 % | **yes, in all solvers that read the key** |

**Proposed, not part of this item:** a run in time with `solver.pressure_abs_tol` says when a pressure solve ended by that floor before it met its relative tolerance.
The linear solver knows which of the two ended it, so the test is exact and costs nothing.

Gas steps that end at `fluid.inner_iterations` are no such case with `net`: at the default cap of 30 the error was 7e-6 at steps of 0.5 s and of 0.05 s, with a cap of 3
0.06 and 0.93 percent. They are not reported here.

## Decision

**D1, the measure of a step.** ADR 1704 D5 measures what `kept` holds back. `net` holds nothing back, so what is left has to come from the iterations: they shrink the
change by a factor `q` each, `q = (last / first)^(1 / (n - 1))`, and `last q / (1 - q)` is still to come. After one iteration nothing is known of `q`, and the whole change
counts. It is never more than the change of the step, so a quantity that swings back to where it was does not count as behind. Taken for the largest change of velocity and
of temperature. Only a step that the tolerance ended has one, and only with `net`.

**D2, the run.** Both are summed over the steps. The run lags when what was left exceeds 1 percent, the share of ADR 1704, of the way the quantity went. A way shorter
than 1e-4 of the reference (0.03 K and 0.03 m/s in air) counts as that long: then a settled flow, whose changes are round-off or below the tolerance by right, is not reported. A sum
over the run and not a single step is judged, because the last steps before a steady state always change by less than the tolerance, and harmlessly.

**D3, the number that would do.** What a step leaves is about the tolerance times its reference, so the tolerance named is half a percent of the mean change of a step over the
reference, or less if the measure asks for it, down to a power of ten, and at least ten times below the present one.

**D4, where it is said.** As ADR 1704 D7, `kind` and field `loose_tolerance`: one warning event when it is found; reason and field of the `finish` event, last line of `rcfd run`,
report page, session, and the replies about a project run. One sentence; what to set stands within its first 300 characters.

**D5, `validate`.** Rule `SV322`, a warning: `fluid.inner_tolerance` times the number of steps `solver.end_time / solver.dt` is above 0.01. Each step may leave the tolerance times the reference, so
beyond that the run can be off by 1 percent **even if the gas changes by its whole temperature or by the speed of sound**. That needs no guess of the flow. It is weak on purpose: a run that
changes less needs less, and only the run itself can tell (D2). The default passes it up to a million steps.

**D6.** Nothing is fed back: fields, iteration counts and defaults are bit-identical.

## Checks

`crates/rcfd-api/tests/loose_tolerance_f1644.rs`, the Couette case with `net`, 400 inner iterations, steps of 5e-4 s to 0.1 s unless said. Hosted runs only.

| Id | Check | Limit | Estimate (measured with the prototype) |
|---|---|---|---|
| L1 | 1e-5 and 1e-6 | one warning event; `finish` and status have the field, `reason` the sentence; the rise is off by more than 1 percent | 30 and 8.6 percent |
| L2 | the same with the tolerance that L1 names | nothing said; the rise within 1 percent of that at 1e-11 | 1e-8, 0.06 percent |
| L3 | the default, 1e-8 | nothing said | 0.09 percent left |
| L4 | without viscous heating (steady from the start), 1e-4, 1e-6, 1e-8 | nothing said | silent |
| L5 | gas at rest, a lid at 5 m/s, 20 steps of 1e-4 s, `low_mach`: 1e-4 and 1e-5 | the first warns, the second does not; mean speed off by more than 1 percent and by less | 2.2 and 0.18 percent |
| L6 | L1 in a session | one warning event, the status has the field | as stated |
| L7 | a project run (`rcfd-mcp`): `run_status`, `read_metrics`, the notice of its values | all have the tolerance to set | as stated |
| L8 | `SV322` | 2000 steps at 1e-5: yes, with a fix that passes; at 1e-8, and 200 steps at 1e-5: no; constant density: no | as stated |
| L9 | `varden_ideal_hash`, `end_time_landing_w48k`, `end_time_snap_w48z`, F-1623's tests in time | unchanged, green | equal |

Committed mutation: a step of one iteration counts as finished; L1 must fail.

Done if every row holds. Not covered: pressure is not judged; a slow drift after a large change is judged against the whole way; a single cell can be off by more than
the largest change suggests (a point near a turning value was 11 percent off its own small speed where the mean was off by 0.7 percent, and nothing was said).
At 1e-7 and steps of 5e-4 s the error of 0.67 percent is below the limit and not reported.

## Addendum 1: the code (2026-12-28)

Built as registered. No existing test, golden, patch or count of another item was edited. The two notices of a run that is not right in time, this one and `held_back`, go
through one path (`TimeNotice`); a run has at most one. The hosted run 52236136575 stopped at clippy before any test, on two missing doc comments: the working machine had no memory
for clippy, so it had not run there. The results follow.

## Addendum 2: the default at short steps (2026-12-28)

Not covered by the notice: the default 1e-8 is 0.87 percent short at steps of 5e-5 s, just below the limit of 1 percent, so nothing is said. `docs/case-schema.md` now gives that number and
what to set: a tolerance ten times smaller with a step ten times shorter, about half a percent of the change of one step over the temperature.

## Results of hosted run 52238217487 (2026-12-28), Windows: every check holds

| Id | Result |
|---|---|
| L1 | 1e-5: 29.8 percent off, 1e-6: 8.6 percent, both reported once |
| L2 | the 1e-8 that both name: 0.061 percent off, quiet |
| L3, L4 | quiet |
| L5 | 1e-4: 2.2 percent, reported; 1e-5: 0.18 percent, quiet |
| L6, L7, L8 | as registered |
| L9 | `varden_ideal_hash`, both `end_time` tests, `transient_variable_density` and F-1623's and F-1624's tests green |

fmt and clippy passed in the same run. Addendum 2 (docs only) came after it. The mutation patch has not run on a runner; it runs with the pull request.

## For the lead: roadmap entries

Proposed status: done.

> ADR 1725, 2026-12-28, done on condition that the committed mutation fails as it must in the pull request: a gas run in time whose fluid.inner_tolerance ends its steps too early says so and names the tolerance that will do (1e-5: 29.8 percent off, 1e-6: 8.6 percent, the 1e-8 it names: 0.06 percent), and rule SV322 finds one that is too loose for any flow. No result changes.
