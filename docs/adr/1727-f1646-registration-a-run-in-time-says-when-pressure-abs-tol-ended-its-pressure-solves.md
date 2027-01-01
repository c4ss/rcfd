# ADR 1727: F-1646 registration: a run in time says when `solver.pressure_abs_tol` ended its pressure solves too early

Status: **DONE 2026-12-28, every check holds; registered before any code of F-1646 was committed.** A prototype was measured first, and D2's limits were chosen from those measurements.

Brief: [f1646-pressure-abs-tol.md](briefs/f1646-pressure-abs-tol.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. The branch
stands on that of F-1644.

Size (agent): done; 0; 0; 0; 121788

## Fault

A linear pressure solve ends when its residual, the L2 norm over the cells of the volume or mass flow that does not balance, has fallen by `solver.pressure_rel_tol` **or** is below
`solver.pressure_abs_tol`. The second is an absolute number that knows nothing of the size of the flow. Lid-driven box of 16 x 16 cells, `nu = 0.01`, 20 steps
of 0.02 s, `bdf2`, against a floor of 1e-30; the error is that of a speed at a point. No run said anything:

| `pressure_abs_tol` | 1e-4 | 1e-5 | 1e-6 | built-in, 1e-14 |
|---|---|---|---|---|
| `piso` | -1.5 % | 0.06 % | 0.05 % | below 1e-10 |
| `piso` with buoyancy | **-3.9 %** | -1.1 % | -0.12 % | below 1e-10 |
| `piso`, `fractional_step` | 4.1 % | 0.18 % | 0.004 % | below 1e-10 |

**The built-in 1e-14 is not harmless in a small box**, as ADR 1725 said. The same flow at 1 mm/s, mean speed: 0.03 percent off in 1 mm, **1.6 percent in 0.1 mm, 35 percent in 0.01 mm**.
The default stays (bits); the notice says it.

## Decision

**D1, how a solve ended.** Exact, from the solver's own numbers: the residual left is at most the floor and above the relative tolerance times the first one. Kept for the pressure solves
of the present step of `piso`, `pimple`, the fractional step, variable density in time and VOF.

**D2, the run.** Per step: what the last solve left, if the floor ended it, against the largest first residual of the step's solves. Both are summed over the steps, as in ADR 1725 D2, and the
run is reported when the first sum is above **2 percent** of the second. A first residual below 1 percent of the flow through the cells (same norm) counts as that much, so nothing below 2e-4 of the flow
is reported. With the 1 percent and 1e-4 of ADR 1725, runs were reported whose values were off by 7e-6 to 5e-4 (1e-6 in the table, and the box run to its steady state). A step in which no face
has 1e-9 m/s is not judged: a flow that has died away has only round-off and the floor left, and the restart of one would be reported.

**D3, the number that would do.** Half of the least that D2 reports at the mean flow of the run, down to a power of ten and at least ten times below the present one. Then no solve leaves enough to be reported.

**D4, where it is said.** As ADR 1725 D4, `kind` and field `pressure_floor`; it can stand beside `held_back` or `loose_tolerance`. It names how many of the pressure solves ended at the floor and
the part of their first residual that was left, on average. The sentence says "can be off", since the error depends on the flow (above: 0.06 to 1.1 percent at the same share).

**D5, a steady run is quiet, on purpose.** It may leave its solves unfinished: the next iteration goes on with the rest, and its own criterion looks at the first residual of the pressure
equation, the same imbalance. Measured with `simplec` on the same box: with 1e-3, 1e-4 and 1e-5 and tolerances of 1e-6 it ends as **not converged** (values off by 100, 11 and 1.5 percent), and in small boxes with the
built-in floor too. It reported converged only where the floor was fine for the tolerance asked: 1e-5 with tolerances of 1e-3, 0.08 percent off. So a floor that matters already shows, though its name is not said there.

**D6.** No rule in `validate`: what is enough depends on the flow, which only the run knows.

**D7.** Nothing is fed back: fields, iteration counts and defaults are bit-identical.

## Checks

`crates/rcfd-api/tests/pressure_floor_f1646.rs`, the box above unless said. Hosted runs only. Reference: a floor of 1e-30.

| Id | Check | Limit | Estimate (measured with the prototype) |
|---|---|---|---|
| P1 | 1e-4, `piso`, with buoyancy, and `fractional_step` | one warning event; `finish` and status have the field, `reason` the sentence; all solves counted; the speed off by more than 1 percent | 1.5, 3.9, 4.1 percent |
| P2 | the same with the floor that P1 names | nothing said; the speed within 0.5 percent | 1e-7 |
| P3 | 1e-6 and the built-in floor | nothing said | 1 percent of the way left |
| P4 | the box to 40 s at 1e-6; a box at rest at 1e-4 | nothing said | silent |
| P5 | `simplec`, 1e-5, tolerances 1e-6, 500 iterations | nothing said, state `not_converged` | as stated |
| P6 | a box of 0.1 mm at 1 mm/s with the built-in floor | P1 with the mean speed; with the floor it names P2 | 1.6 percent |
| P7 | other solvers: VOF, a tilted pool, 1e-2; gas, the lid case of ADR 1725 L5, 1e-7 | said, mean speed off by more than 1 percent; quiet with the built-in floor | 9.5 and 1.1 percent |
| P8 | P1 in a session | one warning event, the status has the field | as stated |
| P9 | a project run (`rcfd-mcp`): `run_status`, `read_metrics`, the notice of its values | all have the floor to set | as stated |
| P10 | `varden_ideal_hash`, `end_time_landing_w48k`, `end_time_snap_w48z`, `f286_default_bits`, F-1644's tests | unchanged, green | equal |

Committed mutation: a solve that the floor ended counts as finished; P1 must fail.

Done if every row holds. Not covered: **VOF at a floor between**: the tilted pool was 2.5 percent off at 1e-4 (0.5 at 1e-3, 0.1 at 1e-5) and nothing was said, because the light gas moves a lot for a small
imbalance; VOF with cavitation; overset meshes, whose pressure solves are others; the solves of a pressure-lag estimate; a solve that ends at `solver.pressure_max_iter`.

## Addendum 1: the code (2026-12-28)

Built as registered; no existing test, golden, patch or count of another item was edited. The program on the cases of P1 to P3 and P5 to P7: P1 1.5, 3.9 and 4.1 percent off with 40 of 40 (fractional step: 20 of
20) solves ended by the floor, quiet and at most 3e-5 off with the 1e-7 it names; P6 1.6 percent, quiet at the 1e-18 it names; P7 9.5 and 1.1 percent. The restart of a flow that has died away is quiet.
The hosted run follows.

## Results of hosted run 52243357862 (2026-12-28), Windows: every check holds

| Id | Result |
|---|---|
| P1, P2 | 1.46, 3.79 and 3.69 percent off, reported once; quiet at the 1e-7 each names, 1.3e-5 and 3.3e-5 off for the first two |
| P3, P4 | quiet |
| P5 | `not_converged`, quiet |
| P6 | 1.58 percent off with the built-in floor; quiet and 5e-7 off with the 1e-18 it names |
| P7 | 9.46 and 1.10 percent off, reported; quiet with the built-in floor |
| P8, P9 | as registered |
| P10 | green |

The mutation patch has not run on a runner; it runs with the pull request.

## Amendment 1: the reference of the small boxes, and what the notice names (2026-12-28, before its code)

**The reference was wrong.** The errors of the small boxes in "Fault" and in P6 are against the same box with `pressure_abs_tol = 1e-30`, which still had the built-in floor of the momentum solves in it (ADR 1728). Against
the box of 1 m at 1 m/s, which has the same scaled equations, the built-in floors give:

| Box, lid at 1 mm/s | mean speed | speed at the point | said before, mean speed |
|---|---|---|---|
| 1 mm | -1.3 % | -0.5 % | 0.03 % |
| 0.1 mm | 0.3 % | -1.3 % | 1.6 % |
| 0.01 mm | -36 % | -116 % | 35 % |

In 0.1 mm the two floors err in opposite ways on the mean speed, so it looks right there and the point does not. The other rows of this record are boxes of 1 m, where the momentum floor does not act (1e-15 in ADR 1728), a pool and
a gas flow at 5 m/s; they stand.

**D3 and D4, amended: the notice names one way out.**
- `solver.pressure_abs_tol`, as in D3, where the user set that key and the flow is not small.
- `solver.flow_abs_tol = 1e-10` (ADR 1728) otherwise. The built-in floor ends a solve too early only in a small flow, and there the momentum floor does too, which `pressure_abs_tol` does not reach.

A flow is small when the floor of its momentum solves is more than 1 percent of the momentum that goes through its cells (the norm of ADR 1728 D1, mean over the steps): the share below which D2 judges nothing, for the other
equation. The fields `enough` and `flow_abs_tol` become `set_key` and `set_value`, also in `steady_floor`.

Checks, limits unchanged:

| Id | Changed | Estimate |
|---|---|---|
| P1, P2 | also: the key named is `solver.pressure_abs_tol` | as measured |
| P6 | the reference is the box of 1 m, scaled; the quantity is the speed at the point, as in P1, since the mean speed hides the error; the key named is `solver.flow_abs_tol` | 1.3 percent, then 1e-10 |
| P11, new | P6 with `pressure_abs_tol = 1e-13` set by the user: `solver.flow_abs_tol` is named, and `pressure_abs_tol` is not | over 1 percent, then 1e-10 |

## Results of amendment 1, hosted run 52256851719 (2026-12-28), Windows: every check holds

On the whole stack from F-1623 to F-1647, merged with batch 41; 65 tests green.

| Id | Result |
|---|---|
| P1, P2 | 1.46, 3.79 and 3.69 percent off; `solver.pressure_abs_tol = 1e-7` named; with it 1.3e-5, 3.3e-5 and 5.9e-6 off, quiet |
| P6 | 1.52 percent off at the point against the box of 1 m; `solver.flow_abs_tol = 1e-10` named; with it 3.1e-11 off, quiet |
| P11 | 116 percent off; the same key named, 3.1e-11 off with it |
| P3 to P5, P7 to P10 | as before |

## For the lead: roadmap entries

Proposed status: partial.

> ADR 1727, 2026-12-28, partial: a run in time says when solver.pressure_abs_tol, set or built in, ended its pressure solves too early (runs 1.1 to 9.5 percent off), and names one key to set, with which it is right. No result changes.

> Gap: Every check holds, but amendment 1 corrected the reference of the small boxes after the first run, so the lead decides on done. The committed mutation has not run yet. With VOF 2.5 percent can go unsaid; overset meshes are not looked at.
