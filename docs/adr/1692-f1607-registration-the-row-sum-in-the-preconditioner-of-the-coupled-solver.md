# ADR 1692: F-1607 registration: the row sum in the preconditioner of the coupled solver

Status: **DONE 2026-12-31**: R0 to R8 hold (addendum 1), and so does R9 of amendment 1 (addendum 2); registered on the same day, written before any code of F-1607 and before any run of its checks. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1607-coupled-schur.md` ([the brief](briefs/f1607-coupled-schur.md)). Rules: `docs/process/agent-rules.md`, version 10. It carries out the draft in addendum 2 of [ADR 1687](1687-f1602-registration-why-an-open-mass-balance-grows-on-one-row-of-cells.md).

Size (agent): done; 0; 0; 0; 100000

## The fault

On a mesh one cell deep, with cells taller than about 1.34 times their length, the coupled solver blows up at its default linear tolerance when the viscosity is large. The user gets a warning ([ADR 1608](1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md)). ADR 1687 derives why: the Schur matrix of the preconditioner uses only the diagonal of the momentum matrix, so the pressure correction overshoots. Its closed form named the end of 26 of 26 new boxes in advance and the growth of 8 of 8 within 2.6 %. One of its 26 references missed its own limit by 0.8 %, so F-1602 is partial, and the cause does not count as shown as registered there.

## The change

The preconditioner builds `S = C - sum_k D_k diag(M_k)^-1 G_k`. With the key, `diag(M_k)` in this product is replaced by the row sum of `M_k`: the diagonal minus the sizes of the other entries. Nothing else changes: not `rAU`, the flux, the equations, the velocity correction with ILU(0), or the stop of GMRES. The linear system keeps its solution; the way there and the point of the stop move.

**Published source.** Elman, Howle, Shadid, Shuttleworth and Tuminaro, *A taxonomy and comparison of parallel block multi-level preconditioners for the incompressible Navier-Stokes equations*, [report SAND2007-2761](https://www.math.ttu.edu/~vhowle/publications/SAND2007-2761.pdf), section 3.1.2, read: SIMPLEC takes "the absolute value of the row sums" of the momentum matrix in the Schur matrix. They also use it in the velocity correction; here that keeps its ILU(0). The idea is from Van Doormaal and Raithby, *Numerical Heat Transfer* 7 (1984) 147-163, which I could not read.

**The row sum is positive for `alpha_u` below 1.** The relaxation sets the diagonal to at least the sum of the sizes of the other entries over `alpha_u`. The row sum is then at least `(1 / alpha_u - 1)` times that sum. At `alpha_u` 1 it can be 0, so the key is refused there.

**What the closed form says.** In ADR 1687 `sigma` and the `g` in `rho g` are both multiplied by `theta = 1 / (s2 + (1 - s2) / (1 - kappa))`. The largest `|x|` over 2 to 400 cells and `a` from 0.05 to 1e5 is then 0.50 for `alpha_u` 0.5, 0.81 for 0.9 and 0.98 for 0.99. Evaluated, not proven for all `a`. It holds for one row at large viscosity only.

**The key.** `solver.coupled_schur = "diagonal"` (default, today's bits) or `"row_sum"`. Left out of the case hash and of written cases at its default. `"row_sum"` is an error that names the key with any algorithm but `coupled` and with `alpha_u` 1. The library-only mode of ADR 1097 refuses it.

## The cases

**A, one row.** Closed boxes 1 m long, the upper side at 1 m/s, `central`, `nu` 1e5, 400 iterations from rest at the default linear tolerance, 18 and 45 cells. None has been run. The reference is the solver without the key at 1e-10.

| `alpha_u` | `a` | `abs(x)` today, 18 and 45 cells | Prediction today | `abs(x)` with the key | Prediction with the key |
|---|---|---|---|---|---|
| 0.9 | 0.5 | 0.18, 0.19 | settles | 0.09, 0.09 | settles |
| 0.9 | 1.6 | 1.32, 1.37 | blows up | 0.29, 0.29 | settles |
| 0.9 | 2.3 | 2.49, 2.61 | blows up | 0.45, 0.45 | settles |
| 0.9 | 4 | 5.72, 6.22 | blows up | 0.65, 0.65 | settles |
| 0.9 | 7 | 9.91, 11.2 | blows up | 0.75, 0.75 | settles |
| 0.9 | 20 | 14.1, 16.7 | blows up | 0.80, 0.80 | settles |
| 0.5 | 2.3 | 1.30, 1.34 | blows up | 0.37, 0.37 | settles |
| 0.5 | 4 | 1.83, 1.89 | blows up | 0.40, 0.40 | settles |

"Settles" and "blows up" as in ADR 1687: within 1e-8 m/s of the reference, or more than 1e-3 m/s away or no number.

**B, against the segregated solver.** The boxes of A with 18 cells, `alpha_u` 0.9 and `a` 1.6, 2.3, 4 and 7, at `nu` 1000. That is above the `nu*` of each (at most 165), so today all four blow up. A smaller viscosity than in A keeps the rounding of the pressure low.

**C, inertia.** The square cavity of 32 by 32 cells at Reynolds number 400, `linear_upwind`.

**D, turbulent.** The coupled solver refuses every turbulence model, so no case file can run one. What the repair meets in a turbulent flow is an eddy viscosity that varies strongly from cell to cell, on thin cells at the walls. That is tested through the library with a given one. A channel 1 m high and 4 m long, 40 by 32 cells, the largest cell across 20 times the smallest, uniform inflow of 1 m/s, fixed pressure at the outlet, `nu` 5e-5 (Reynolds number 20000), `linear_upwind`. The eddy viscosity is that of the logarithmic law with a linear shear stress, `0.41 u_tau d (1 - d)`, `d` the distance to the nearer wall over 1 m and `u_tau` 0.05 m/s. It reaches 100 times `nu`. This is the mean flow of a turbulent channel with a frozen model. It is not a validation, and it does not test the interplay with a model that is solved along.

**The segregated solver** for B, C and D is `SimpleSolver` with SIMPLE, the same `alpha_u` 0.9 and `alpha_p` 0.1. With the same `alpha_u` both have the same coefficient in the interpolation of the flux, so they solve the same discrete problem (derivation in [ADR 1097](1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md); without body force and on straight meshes its other differences vanish). The coupled runs keep the default linear tolerance. Both run until the velocity changes by at most 1e-12 m/s in ten iterations in a row, or to the cap: 5000 coupled, 40000 segregated. The measure `m` is that of ADR 1097: the largest difference over `ux`, `uy` and `p - mean(p)`, each over its largest value. In B `uy` is rounding, so only `ux` and `p` count there.

**E, the boxes of ADR 1620.** 88 closed boxes, 40 of them with 4 rows, as listed there: `lid` and `drag`; 10 and 32 cells; `a` 0.8 and 2.5; 1 and 4 rows; `(nu, U)` = (500, 1), (5, 0.01), (5e4, 100), (0.05, 1), (5e-4, 0.01); and the 8 one-row boxes at (500, 1) on a stretched mesh. Their results without this key are known.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R0 | the 16 references of A stand: in the last 10 iterations the velocity changes by at most 1e-9 m/s | all 16 | a tenth of the row for the same discrete problem in [tolerances.md](../process/tolerances.md); 1e-10 lies in the noise, by addendum 2 of ADR 1687 | 1e-10 | 10 | code verification |
| R1 | without the key the 16 boxes of A end as predicted, 14 of them by blowing up | all 16 | the closed form of ADR 1687, section "The amplification", and its T1 | 16 | exact | code verification |
| R2 | **with the key the 16 boxes of A settle:** velocity from the reference | all 16; `<= 1e-8` m/s | tolerances.md, same discrete problem by two routes | 1e-10 | 100 | code verification |
| R3a | **B: the settled answer is that of the segregated solver,** `m` | all 4; `<= 1e-8` | as R2, and V1 of ADR 1097 | 1e-10 | 100 | code verification |
| R3b | **C, the flow with inertia,** `m` | `<= 1e-8` | as R3a | 1e-10 | 100 | code verification |
| R3c | **D, the turbulent flow,** `m` | `<= 1e-8` | as R3a | 1e-10 | 100 | code verification |
| R3d | negative control of R3b: the segregated solver with `alpha_u` 0.7 | `m >= 1e-5` | V2 of ADR 1097 | 1e-4 | 10 | code verification |
| R4 | the 84 shapes and 149 boxes of F-1485, its test unedited, on a scratch copy whose default is `row_sum`: each settles within 1e-8 or is told | all; how many are told is reported | [ADR 1617](1617-f1485-registration-the-hold-of-the-mass-balance-judged-on-new-shapes.md) | none told | exact | code verification |
| R5 | E with the key: velocity from the reference over `U`, for every box whose reference changes by at most 1e-9 of `U` in its last 10 iterations; at least 80 must be judged | `<= 1e-8` | S1 and S2 of ADR 1620 | 6.6e-9, the worst there with another repair | 1.5 | code verification |
| R6 | the key with `simple`, `simplec`, `piso`, `pimple`, and with `alpha_u` 1 | an error at `solver.coupled_schur` | the message must name the key | error | exact | code verification |
| R7 | the existing coupled tests and `baseline_hashes`, unedited, at the default | pass | rule 3 | pass | exact | unchanged default output |
| R8 | **iterations beside today's** where today's solver settles: the 2 boxes of A with `a` 0.5, C and D. Outer iterations until the change stays at most 1e-8 m/s, and GMRES steps up to there, with the key and without | reported | - | not known | none (reported) | code verification |

R5 has little margin, because in thin fluid 400 iterations hardly suffice, with or without the key.

The draft had a check of the speed at which a box settles. It is reported with R2 now, beside `|x|`, and has no limit: a box may settle faster than `|x|` says whenever GMRES takes a second step.

**Mutation,** committed: the key takes the diagonal after all. R2 must fail.

**Decision rule.** Done if R0 to R7 hold and the mutation is caught. If R1 misses, the closed form is wrong for new boxes and the key is not delivered. If R2, R3a, R3b, R3c, R4 or R5 misses, the key is not delivered. If R0 or R3d misses, partial, because the comparison is then weak. A reference that does not stand decides nothing in R2 and counts as missed. A change of the default is the maintainer's decision; R8 gives numbers for it.

**What could go wrong.** With several rows ILU(0) is not exact, and the closed form says nothing. With `alpha_u` near 1 and no wall near, the row sum is a small share of the diagonal. The wide part of the Schur matrix, which couples every second cell, then dominates. The AMG may handle that badly and GMRES may need more steps; R8 would show it. The solve may still stop with the mass balance open: the repair only keeps that from growing.

**Not covered.** A turbulence model solved along, bodies in the fluid (solid cells), body forces beyond those in R4, skewed meshes beyond R4, and three-dimensional flow beyond its plates and rods. Windows is left to the checks of the pull request.

**Runs.** One, on ubuntu-24.04, after the lead has read this and the code. At most 60 minutes, 1 job hour.

## Addendum 1 (2026-12-27): results

[Run 52160816619](https://github.com/c4ss/rcfd/actions/runs/52160816619) on ubuntu-24.04, the tree of `7702c9aa6` and the workflow file, 10 minutes, ended green.

| Id | Measured | Limit | Met |
|---|---|---|---|
| R0 | 16 of 16 references stand; the most any moves is 6.1e-11 m/s | all; 1e-9 | yes |
| R1 | 16 of 16 as predicted: 2 settle, 14 blow up, at least 5.4e77 m/s away | all | yes |
| R2 | 16 of 16 settle with the key; the farthest is 1.2e-11 m/s away | all; 1e-8 | yes |
| R3a | `m` 4.1e-11, 7.4e-11, 2.1e-10, 6.0e-10 for `a` 1.6, 2.3, 4, 7 | all 4; 1e-8 | yes |
| R3b | cavity, Reynolds number 400: `m` 8.5e-11 | 1e-8 | yes |
| R3c | channel with the given eddy viscosity: `m` 9.3e-11 | 1e-8 | yes |
| R3d | `m` 2.7e-2 | at least 1e-5 | yes |
| R4 | 233 of 233 settle, none told; the farthest is 6.9e-12 away | all | yes |
| R5 | 88 of 88 judged; the farthest is 2.6e-9 away | at least 80; 1e-8 | yes |
| R6 | all five refused by name | all | yes |
| R7 | the coupled tests of `rcfd-fv` and `rcfd-api` and `baseline_hashes` pass; those that main ignores were not run | pass | yes |
| R8 | below | reported | - |
| Mutation | caught: R2 fails for the 14 boxes that blow up today | caught | yes |

A, at the default linear tolerance after 400 iterations:

| Cells | `a` | `alpha_u` | Reference moves, m/s | Today from the reference, m/s | With the key from the reference, m/s | `abs(x)` with the key | With the key: iterations, GMRES steps to 1e-8 |
|---|---|---|---|---|---|---|---|
| 18 | 0.5 | 0.9 | 4.8e-15 | 2.3e-15 | **2.9e-15** | 0.09 | 8, 8 |
| 45 | 0.5 | 0.9 | 2.2e-14 | 1.5e-14 | **7.8e-15** | 0.09 | 8, 8 |
| 18 | 1.6 | 0.9 | 6.4e-12 | 2.8e78 | **2.0e-12** | 0.29 | 12, 12 |
| 45 | 1.6 | 0.9 | 6.1e-11 | 4.8e78 | **1.2e-11** | 0.29 | 12, 12 |
| 18 | 2.3 | 0.9 | 2.0e-12 | 1.4e78 | **3.9e-13** | 0.45 | 17, 17 |
| 45 | 2.3 | 0.9 | 1.9e-11 | 1.6e79 | **2.0e-12** | 0.45 | 17, 17 |
| 18 | 4 | 0.9 | 1.5e-12 | 1.4e78 | **1.1e-12** | 0.65 | 27, 27 |
| 45 | 4 | 0.9 | 1.0e-11 | 9.6e78 | **6.3e-12** | 0.65 | 27, 27 |
| 18 | 7 | 0.9 | 7.2e-13 | 9.8e77 | **3.3e-13** | 0.75 | 36, 36 |
| 45 | 7 | 0.9 | 6.4e-12 | 2.7e78 | **2.4e-12** | 0.75 | 36, 36 |
| 18 | 20 | 0.9 | 2.7e-13 | 5.4e77 | **1.4e-13** | 0.80 | 38, 38 |
| 45 | 20 | 0.9 | 2.0e-12 | 1.5e78 | **1.5e-12** | 0.80 | 37, 37 |
| 18 | 2.3 | 0.5 | 4.6e-12 | 8.8e77 | **1.1e-12** | 0.37 | 18, 18 |
| 45 | 2.3 | 0.5 | 4.1e-11 | 2.6e78 | **1.0e-11** | 0.37 | 18, 18 |
| 18 | 4 | 0.5 | 2.3e-12 | 1.0e78 | **5.2e-15** | 0.40 | 16, 16 |
| 45 | 4 | 0.5 | 2.0e-11 | 2.2e78 | **1.2e-11** | 0.40 | 16, 16 |

R8, where today's solver settles, up to a change of at most 1e-8 m/s:

| Case | Today: iterations, GMRES steps | With the key |
|---|---|---|
| A, `a` 0.5, 18 and 45 cells | 12, 12 | 8, 8 |
| C, cavity | 185, 3781 | 185, 3253 |
| D, channel | 45, 616 | 44, 666 |

In GMRES steps that is a third less, 14 % less and 8 % more.

**Does it settle, or does it only grow later?** It settles, as far as this can be seen. In the boxes of A GMRES still takes one step in each iteration up to 1e-8 m/s. That is the regime in which today's error grows. With the key the error falls in it, and after 400 iterations every box is within 1.2e-11 m/s of its reference. Today's solver has blown up by then in all 14 boxes. The run alone cannot exclude a growth so slow that 400 iterations do not show it. The closed form does, for one row at large viscosity: its largest factor is 0.80 for these boxes.

**What this is not.**

- The boxes of ADR 1687 themselves were not run with the key, nor was its box of 50 cells with `a` 1.45. The nearest one here has 45 cells and `a` 1.6. T0 stays missed there.
- The rate of the closed form with the key is not confirmed. The boxes with tall cells reach 1e-8 m/s sooner than `abs(x)` alone gives (37 iterations against about 83 for `a` 20). No rate was printed.
- D is no validation of a turbulent flow. The coupled solver takes no turbulence model.

**Numbers to read with care.**

- For boxes that blow up, the log also prints iterations "to 1e-8" and "settled true" for today's solver (R3a). They mean nothing: once the residual overflows, GMRES returns without a step and the velocity no longer changes. The checks do not use them.
- In R3b the segregated solver ran to its cap of 40000 iterations without ten changes in a row below 1e-12 m/s. The test did not print how much it still moved.
- In R5 one reference moves by 9.9e-10 of `U`, just inside the 1e-9 that makes it count.

**Decision by the rule:** R0 to R7 hold and the mutation is caught, so **done**. The key is delivered and the default is unchanged.

**What I recommend next.** First bring this to main as it is, opt-in, and let its pull request run Windows. Then let the warning of ADR 1608 name this key beside `solver.pressure_rel_tol`, since that is where a user meets the fault. The default should not change on these numbers: with several rows only two cases were counted, one better and one worse.

**Deviations.** The sources of R0 and R1 were reworded for the process report before the registration was handed over, R0 after the code was drafted; no limit changed. Existing tests edited: none. Hosted time: 0.17 of 1 job hour.

Size (actual): done; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1607: done. One follow-up is proposed, without a number.

> ADR 1692, 2026-12-27, done: with solver.coupled_schur = row_sum the coupled solver settles on one row of tall cells: 16 of 16 new boxes within 1.2e-11 m/s (limit 1e-8), 14 of which blow up without it. Its flow is that of SIMPLE within 6e-10 on one row, in a cavity at Re 400 and in a channel with a given, frozen eddy viscosity. The coupled solver takes no turbulence model at all, so this validates no turbulent flow. The default keeps its bits. Not run on Windows.

## Amendment 1 (2026-12-27, before its code and its run): the boxes of F-1602 themselves

The lead asked for this after reading addendum 1. That addendum had to say that the boxes of ADR 1687 were not run with the key. No limit above changes.

**The boxes.** The 14 of ADR 1687 that blow up, with their numbers as registered there: 1 m long, one row, lid at 1 m/s, `central`, 400 iterations from rest at the default linear tolerance. Eight are from its T1, at `nu` 1e5. Six are from its T2, at three times the viscosity `nu*` above which the error grows. Each is run with the key and without. The reference is the solver without the key at 1e-10. How the 14 end without the key is known; how they end with it is not.

| `alpha_u` | `a` | Cells | `nu` | `abs(x)` today | `abs(x)` with the key |
|---|---|---|---|---|---|
| 0.9 | 1.45 | 20, 50 | 1e5 | 1.12, 1.15 | 0.24, 0.24 |
| 0.9 | 1.7 | 20, 50 | 1e5 | 1.49, 1.53 | 0.32, 0.32 |
| 0.5 | 1.95 | 20, 50 | 1e5 | 1.13, 1.16 | 0.38, 0.38 |
| 0.5 | 2.6 | 20, 50 | 1e5 | 1.44, 1.48 | 0.36, 0.36 |
| 0.9 | 3.5 | 10 | 1005 | 3.99 | 0.61 |
| 0.9 | 6 | 14 | 552 | 8.10 | 0.73 |
| 0.9 | 2.75 | 20 | 218.1 | 3.38 | 0.52 |
| 0.9 | 4.5 | 28 | 234.6 | 7.04 | 0.68 |
| 0.9 | 2.2 | 20 | 122.4 | 2.33 | 0.43 |
| 0.9 | 1.7 | 12 | 142.2 | 1.40 | 0.32 |

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R9 | the 14 boxes: with the key each is close to its reference, and without the key each blows up, more than 1e-3 m/s away or no number | with the key all 14 `<= 1e-8` m/s; without it all 14 blow up | the row "Same discrete problem by two routes" of [tolerances.md](../process/tolerances.md); the lid moves at 1 m/s | 1e-10 | 100 | code verification |

The limit is that of R2 and comes from the table, not from a result. A reference that moves by more than 1e-9 m/s in its last 10 iterations (as in R0) decides nothing, and R9 is then missed. The reference with 50 cells and `a` 1.45 is the one that missed T0 of ADR 1687; it moves by 1.008e-10 m/s. That miss stays recorded there.

**If one box still grows or ends farther away, R9 is missed and F-1607 is partial.** Until R9 has run the item is partial too. The committed mutation must make R9 fail as well as R2.

**Two numbers that addendum 1 had to name as not printed.** Both are reported and have no limit.

- The settling rate with the key, for the boxes of A and of R9: the mean factor of `max_du` per iteration, from the first iteration in which it is at most 1e-2 of its value in the first iteration to the first in which it is at most 1e-8 of it. It is printed beside `abs(x)`.
- How much the segregated solver still moves at its end, for B, C and D: the largest `max_du` of its last 10 iterations.

**Run.** With the pull request: one on Linux and one on Windows, after the lead has read this. The other rows of the table run again with it, because they are in the same test file.

## Addendum 2 (2026-12-31): R9 holds, on main and on both systems

The branch was brought onto main (`a37d384dc`), where `solver.residual_norm = "speed"` of F-1487 had come to stand at the same place; both refusals stay. [Run 52914611557](https://github.com/c4ss/rcfd/actions/runs/52914611557) on ubuntu-24.04 and [run 52914666441](https://github.com/c4ss/rcfd/actions/runs/52914666441) on windows-latest, both green in every step. The numbers are those of Linux; the farthest box with the key is 3.5e-11 m/s away on Windows too.

| `alpha_u` | `a` | Cells | `nu` | Reference moves, m/s | Without the key, m/s away | With the key, m/s away | `abs(x)` with the key | Rate seen |
|---|---|---|---|---|---|---|---|---|
| 0.9 | 1.45 | 20 | 1e5 | 1.0e-11 | 3.7e78 | **1.6e-12** | 0.24 | 0.20 |
| 0.9 | 1.45 | 50 | 1e5 | 1.0e-10 | 3.5e78 | **8.6e-12** | 0.24 | 0.20 |
| 0.9 | 1.7 | 20 | 1e5 | 6.3e-12 | 2.5e78 | **2.6e-12** | 0.32 | 0.28 |
| 0.9 | 1.7 | 50 | 1e5 | 7.9e-11 | 4.3e78 | **1.9e-11** | 0.32 | 0.27 |
| 0.5 | 1.95 | 20 | 1e5 | 5.8e-12 | 2.9e72 | **3.1e-12** | 0.38 | 0.41 |
| 0.5 | 1.95 | 50 | 1e5 | 6.4e-11 | 2.4e78 | **3.5e-11** | 0.38 | 0.41 |
| 0.5 | 2.6 | 20 | 1e5 | 5.0e-12 | 1.1e78 | **1.3e-12** | 0.36 | 0.41 |
| 0.5 | 2.6 | 50 | 1e5 | 3.9e-11 | 1.9e78 | **1.1e-11** | 0.36 | 0.41 |
| 0.9 | 3.5 | 10 | 1005 | 3.5e-13 | 7.8e77 | **1.2e-13** | 0.61 | 0.50 |
| 0.9 | 6 | 14 | 552 | 3.7e-13 | 8.7e77 | **3.5e-14** | 0.73 | 0.68 |
| 0.9 | 2.75 | 20 | 218.1 | 2.3e-12 | 2.5e78 | **4.8e-13** | 0.52 | 0.48 |
| 0.9 | 4.5 | 28 | 234.6 | 1.9e-12 | 2.6e78 | **9.0e-13** | 0.68 | 0.50 |
| 0.9 | 2.2 | 20 | 122.4 | 2.7e-12 | 1.6e78 | **2.1e-13** | 0.43 | 0.39 |
| 0.9 | 1.7 | 12 | 142.2 | 2.4e-12 | 5.9e47 | **3.7e-13** | 0.32 | 0.28 |

| Id | Measured | Limit | Met |
|---|---|---|---|
| R9 | 14 of 14 settle with the key, the farthest 3.5e-11 m/s away; without it 14 of 14 blow up; all 14 references stand | all; 1e-8 m/s; 1e-3 m/s | yes |
| R0 to R3, R5, R6 | as in addendum 1 | as there | yes |
| R7 | the coupled tests, the tests of schema, registry and case hashes, and `baseline_hashes`, unedited | pass | yes |
| Mutation | R2 and R9 both fail | caught | yes |

R4 needs a copy with another default and was not run again.

**The settling rate.** With `alpha_u` 0.9 the error falls at least as fast as `abs(x)` says, in all boxes of A and of R9: the rate is 0.73 to 0.97 of it. With `alpha_u` 0.5 it is up to 13 % above it (0.41 against 0.36). So `abs(x)` of the closed form is not the rate itself with the key, and not a bound of the rate seen over so few iterations.

**The segregated solver at its end.** In the last 10 iterations it moves by at most 9.9e-13 m/s in B and 2.8e-12 m/s in the cavity of C, where it ran to its cap; both lie far below the limit of R3.

**Decision by the rule and amendment 1:** R0 to R7 and R9 hold and the mutation is caught, so F-1607 is **done**. The default is unchanged.
