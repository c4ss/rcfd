# ADR 1728: F-1647 registration: a floor of the linear solves as a part of the flow, `solver.flow_abs_tol`

Status: **DONE 2026-12-28, every check holds; registered before any code of F-1647 was committed.**

Brief: [f1647-floor-of-the-flow.md](briefs/f1647-floor-of-the-flow.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. The branch
stands on that of F-1646.

Size (agent): done; 0; 0; 0; 126164

## Fault

The built-in floors of the linear solves are absolute numbers, so a small slow flow is not solved as its large likeness is. A lid-driven box of 16 x 16 cells at Reynolds number 100, 20 steps of 2 percent of
length / speed with `piso` and `bdf2`; error of the mean speed over that of the lid, against the box of 1 m at 1 m/s, which has the same scaled equations:

| Box, lid at 1 mm/s | built-in floors | `pressure_abs_tol = 1e-30` | `simplec`, tolerances 1e-6, built-in | `simplec`, 1e-30 |
|---|---|---|---|---|
| 1 mm | -1.3 % | **-1.3 %** | not converged | converged, 338 iterations |
| 0.1 mm | 0.3 % | **-1.3 %** | not converged | converged, 338 |
| 0.01 mm | -36 % | **-1.3 %** | not converged | converged, 338 |

1 m converges in 89 iterations. **The pressure floor is only half of it.** With it out of the way 1.3 percent stay, the same in all three boxes: the momentum solves have a floor too (1e-14, steady 1e-12), which no
key sets. Below a speed times length of about 1e-6 m2/s their first residual is under it, and the predictor is not solved at all. With `momentum_rel_tol = 1e-2`, which ends the solves before
the floor does, the boxes agree to 1e-15 down to 1e-5 m2/s and are off by 1.3 percent at 1e-6 and 1e-7. ADR 1727 took a small box with a pressure floor of 1e-30 as the reference and could not see this.

## Decision

**D1, the key.** `solver.flow_abs_tol`, a number from 0 to 1e-4, default 0 = off. Before every time step or steady iteration the floors become this part of
- the flow through the cells for the pressure: the L2 norm over the cells of half the sum of |flux| over their faces (ADR 1727 D2), and
- the same times the speed in each cell for the momentum,

both from the flow as it is then. Flux and speed count at least as 1e-9 m/s: a flow that starts from rest has floors near zero and its relative tolerances end the solves. One key for
both, because either floor alone breaks the likeness.

**D2.** If `solver.pressure_abs_tol` is set too, the smaller floor holds for the pressure.

**D3, where.** `simple`, `simplec`, `piso`, `pimple`, the fractional step, variable density and VOF. Refused with a located error where nothing reads it: `coupled`, the compressible solver, `mesh.overset`.

**D4, the notice of ADR 1727** names it after the number that would do: "set solver.pressure_abs_tol = 1e-18, or solver.flow_abs_tol = 1e-10 for any size of flow". Why 1e-10, measured in the box of 1 m
with the pressure floor set to that part of its flow:

| Part of the flow | 1e-4 | 1e-6 | 1e-8 | 1e-10 | 1e-12 |
|---|---|---|---|---|---|
| `piso`, mean speed off | 8e-5 | 7e-7 | 3e-11 | 2e-12 | 0 |
| `simplec`, tolerances 1e-6 | not converged | 93 iterations, 1e-5 | 90, 9e-8 | 90, 0 | 90, 0 |

**D5, a steady run.** One that ends as `not_converged` names the floor when it ended the pressure solves of the last 20 iterations with more than a tenth of their first residual left on average: field `steady_floor` of the
`finish` event and the status, the sentence in `reason`, the last line of `rcfd run`, the report page, and the replies about a project run. A field of its own, since `pressure_floor` says something about time. A run that
converged says nothing. This changes ADR 1727 D5, where a steady run was quiet.

**D6.** Without the key fields, iteration counts and case hashes are bit-identical.

**D7, a slip of F-1646 corrected.** Where the non-orthogonal part of the pressure equation is solved implicitly, no end is kept, and the end of an earlier solve was read again. It is now read once.

## Checks

`crates/rcfd-api/tests/flow_abs_tol_f1647.rs`, hosted runs only, key 1e-10. The difference is the largest of both velocity components over all cells, over the speed of the lid, against the
box of 1 m at 1 m/s **without** the key.

| Id | Check | Limit | Estimate |
|---|---|---|---|
| Q1 | 1, 0.1 and 0.01 mm at 1 mm/s in time, `piso` and `fractional_step` | 1e-6, no notice | 1e-9 |
| Q2 | the same with `simplec`, tolerances 1e-6 | converged within 2 iterations of the large box, 1e-6 | 1e-7 |
| Q3 | 0.1 mm in time without the key | the notice names `solver.flow_abs_tol = 1e-10` within its first 300 characters | 260 |
| Q4 | the three boxes with `simplec` without the key, and 1 m with `pressure_abs_tol = 1e-5` | `not_converged`, exit code 5, the floor named in `reason`, field and status | as stated |
| Q5 | 1 m with `simplec`: ended by a cap of 30; converged; converged with `pressure_abs_tol = 1e-9` | nothing said | as stated |
| Q6 | the key with `pressure_abs_tol = 1e-4` | bits of the key alone | equal |
| Q7 | `coupled` | refused with the key's name | as stated |
| Q8 | `varden_ideal_hash`, `end_time_landing_w48k`, `end_time_snap_w48z`, `f286_default_bits`, F-1646's and F-1644's tests | unchanged, green | equal |

Committed mutation: the momentum floor stays at 1e-14; Q1 must fail.

Done if every row holds. Not covered: the floors of the energy (1e-14), scalar (1e-300) and turbulence solves (1e-14), read in the code and not run in small boxes; variable density and VOF with the key are built and
not measured; a VOF flow takes the volume flow for its momentum floor, so for a liquid the floor is tighter than meant, by its density.

## Results of hosted run 52252485541 (2026-12-28), Windows: every check holds

| Id | Result |
|---|---|
| Q1 | `piso` 1.0e-11, fractional step 2.8e-11 in all three boxes (limit 1e-6) |
| Q2 | 89 iterations, as many as the box of 1 m, at most 3.2e-15 off, converged |
| Q3 | named within the first 270 characters |
| Q4 | all four `not_converged`; the floor ended 20 of the last 20 solves with 100 percent left, so none was solved at all |
| Q5, Q6, Q7, Q8 | as registered |

The code had not been compiled on the working machine, for lack of memory; fmt and clippy passed in this run. The steady limits (20 iterations, a tenth) were chosen without a measurement; the cases of Q4 and Q5 are far from them on
either side. The mutation patch has not run on a runner; it runs with the pull request.

**In a small box the first of the two ways out that the notice names is not enough.** A smaller `solver.pressure_abs_tol` ends the notice but leaves the momentum floor: the 1.3 percent of the table above, about which nothing
is said. `docs/run-control.md` says so.

## Amendment 1: one way out in the notice (2026-12-28, before its code)

D4 is replaced by amendment 1 of ADR 1727: the notice of a run in time names `solver.flow_abs_tol = 1e-10` alone in a small flow and wherever the user set no floor, and `solver.pressure_abs_tol` alone where they set it and the flow
is not small. That settles the last paragraph of the results above. Q3 also asks that `solver.pressure_abs_tol` is not named as the way out; its limit is unchanged. F-1646 and F-1647 go to main together, so the slip of
D7 is never there alone.

## Results of amendment 1, hosted run 52256851719 (2026-12-28), Windows: every check holds

Q3: `solver.flow_abs_tol = 1e-10` is the one way out named. Q1, Q2 and Q4 to Q8 as before. The run was on the whole stack from F-1623 to F-1647, merged with batch 41.

## For the lead: roadmap entries

Proposed status: partial.

> ADR 1728, 2026-12-28, partial: solver.flow_abs_tol sets the floors of the pressure and the momentum solves as a part of the flow; with 1e-10 boxes of 1, 0.1 and 0.01 mm at 1 mm/s equal their likeness of 1 m to 3e-11 in time and converge in the same 89 iterations. A steady run that the floor keeps from converging says so. Off by default.

> Gap: Every check holds, but amendment 1 changed what the notice names after the first run, so the lead decides on done. The committed mutation has not run yet. Variable density and VOF with the key are built and not measured.

> Follow-up (F-1648, ADR 1729 by the lead's word): The floors of the energy and turbulence solves in small flows. Deps F-1647. Every limit not stated here is registered in the ADR before the run. The absolute floors of the energy, scalar and turbulence solves (1e-14 and 1e-300 now) are measured in boxes and channels of 1, 0.1 and 0.01 mm against the same scaled flow of 1 m, with heat and with k-omega SST. Where one ends a solve too early, solver.flow_abs_tol scales it too, and the small case equals the large one within the limits of ADR 1728 Q1 and Q2. Without the key every result keeps its bits. A planted fault is caught.
