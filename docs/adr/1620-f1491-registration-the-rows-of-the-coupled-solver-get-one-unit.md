# ADR 1620: F-1491 registration: the rows of the coupled solver get one unit

Status: **PARTIAL 2026-12-27, the key is not delivered** (addendum 1); registered on the same day before any code and any run of F-1491. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1491-row-units.md` ([the brief](briefs/f1491-row-units.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch is based on that of F-1487 ([ADR 1615](1615-f1487-registration-res-p-of-the-coupled-solver-in-a-closed-box-without-flux.md)).

Size (agent): done; 0; 0; 0; 80000

## The fault

Of the 24 closed boxes of one row (`lid`, `drag`) in ADR 1615, addendum 1, 14 blow up to about 1e78 times the speed of the lid at the default linear tolerance of 1e-3. At 1e-10 all 24 reach their solution. Today the user gets a warning that names `solver.pressure_rel_tol` ([ADR 1608](1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md)).

## The cause

**What is measured.** Row C1 of ADR 1608: with the continuity rows multiplied by one number and nothing else changed, the box of that record settles, 1.3e-13 from its solution. Row D there: one GMRES iteration removes the momentum residual and leaves the continuity rows unsolved.

**Why, by derivation.** GMRES stops when one norm over all rows has fallen by the tolerance. A momentum row has the unit m^4/s^2, and a change `du` of the velocity makes a residual `a_P du` in it. A continuity row has the unit m^3/s and gets `A du`. The norm adds the two, although the ratio `q = a_P / A` is a **speed**, not a number. So the point at which the solve stops depends on the units in which the case is written. If `tol * q` is large against 1 m/s, the solve may stop as soon as the momentum rows are solved, with the whole mass balance open.

**This orders the boxes of ADR 1615.** For a row of square-section depth one, with cells `h` long and `a h` high, `a_P = nu (2 a + 4 / a) / 0.9` and `A = a h`. No run was needed for this table, but the outcomes were known when it was written.

| Cells | `a` | `q / nu`, 1/m | `1e-3 q` at `nu` 1 | at 100 | at 1e4 |
|---|---|---|---|---|---|
| 16 | 1.5 | 67 | 0.07, settles | 6.7, blows up | 670, blows up |
| 16 | 3 | 43 | 0.04, settles | 4.3, settles slowly (93 and 127 steps) | 430, blows up |
| 40 | 1.5 | 168 | 0.2, settles | 17, blows up | 1700, blows up |
| 40 | 3 | 109 | 0.1, settles | 11, blows up | 1100, blows up |

All 24 outcomes, 10 that settle and 14 that do not, lie on the right sides of one limit between 4.3 and 6.7. The limit is no constant: the turning box of ADR 1608 diverges at 3.2.

**What would show that the cause is wrong,** and has not been run: the same flow in other units. `nu` 500 with a lid at 1 m/s, `nu` 5 with 0.01 m/s, and `nu` 5e4 with 100 m/s are one flow. In exact arithmetic a solver whose stop does not depend on units does the same on all three. By the derivation today's solver blows up at `nu` 500 and settles at `nu` 5 (row U1).

**Where a user meets it.** `q` is about `7 nu / h`, plus a share of the speed. It is large for very viscous fluids and for very small cells: air (1.5e-5 m2/s) in cells of 0.1 um has `q` near 1000 m/s. Several rows of cells hide the fault so far, because the preconditioner is then not exact for the momentum rows, and the solve goes on for longer; no divergence with two rows or more is on record.

## Design

Before the solve, the continuity rows and their right side are multiplied by `mean(a_P) / A`, with `A` the largest face area. That is the number of C1. All residuals in the norm then have one unit. The solution of the system is the same; only the point at which GMRES stops moves. `res_p`, the flux and the watch of F-1482 are computed from the rows as they are without it.

**It is a key, with the default unchanged,** as the lead asks: `solver.coupled_rows = "as_assembled"` (default) or `"one_unit"`. With any algorithm but `coupled` the second value is an error that names the key. The key is left out of the case hash at its default. The library-only mode of ADR 1097 has a linear tolerance of its own and refuses to be combined with it.

One number for all cells is used because it is the one that was measured. On a strongly stretched mesh `a_P / A` differs from cell to cell; group N2 tests that.

**The risk.** Where `q` is below 1 m/s, as in slow flow of a thin fluid, the continuity rows now count for less than today, and the solve may stop earlier. The flows with `nu` 5e-4 and 0.01 m/s are in the family for that.

## The family

88 closed boxes 1 m long, none run before, `central`, from rest, 400 iterations at the default linear tolerance. The reference is the solver without the key at 1e-10.

- N1, 80: `lid` (upper side at speed `U`) and `drag` (also the lower side, at `U / 2`); 10 and 32 cells; cells 0.8 and 2.5 times as high as long; 1 and 4 rows; `(nu, U)` = (500, 1), (5, 0.01), (5e4, 100), (0.05, 1), (5e-4, 0.01). The first three are one flow, and so are the last two.
- N2, 8: the one-row boxes with (500, 1) on a mesh whose last cell is 8 times as long as its first.

A case is judged if its reference stands still: in its last 10 iterations the velocity changes by at most 1e-10 of `U`, and it was not told (as in ADR 1617).

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| U1 | **the cause**, without the key: of the 8 one-row boxes of N1, how many are more than 1e-3 from their reference (or no number) at (500, 1) and within 1e-8 at (5, 0.01) | at least 6, else the cause is not shown and there is no repair | the derivation; 1e-3 is the linear tolerance | 8 | 1.3 | code verification |
| S1 | with the key, every judged case of the 88: velocity from the reference, over `U` | `<= 1e-8` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-11 | 1000 | code verification |
| S2 | of the 88, how many are judged | at least 80, else the evidence is thin and the item is partial | 90 % | 88 | 1.1 | code verification |
| R1 | the 84 shapes and 149 boxes of F-1485, its test unedited, on a scratch copy whose default is `one_unit`: each settles within 1e-8 or is told | all; how many are told is reported | the lead's message | none told | exact | code verification |
| A1 | the 24 `lid` and `drag` case files of ADR 1615 at the default linear tolerance, with `coupled_rows = "one_unit"` and `residual_norm = "speed"`: converge, velocity from the reference | all 24; `<= 1e-8` | the lead's message; as S1 | 24; 1e-11 | exact; 1000 | code verification |
| E1 | the key with `simple`, `simplec`, `piso`, `pimple` | an error at `solver.coupled_rows` | the message must name the key | error | exact | code verification |
| B1 | the existing coupled tests and `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| D1 | for a later decision on the default: the same tests on the scratch copy of R1; which fail, and the GMRES iterations of the 88 with the key and without | reported | - | a digest or a count fails | none (reported) | code verification |

**Mutation,** committed: the factor is 1. S1 must fail.

**Decision rule.** Done if U1, S1, S2, R1, A1, E1 and B1 hold and the mutation is caught. If U1 misses, the cause is not shown and the key is not delivered. If S1 or R1 misses, the item is at most partial, and the cases are named. Making `one_unit` the default changes bits and is a decision of the maintainer; D1 gives the numbers for it.

**Runs.** One, on ubuntu-24.04, after the lead allows it. Windows is left to the checks of the pull request.

**Not covered.** Fluid at rest, where `res_u` stays open (the follow-up of F-1487). Turbulent flow and solids. The mode of ADR 1097. Why a solve that leaves the mass balance open makes the next one worse instead of only no better: ADR 1608 records it, and the repair does not need it.

## Cost

One job of at most 90 minutes, 1.5 job hours.

## Amendment 1 (2026-12-27, before any run): two points of the code, and what a factor of 0 does

The lead read the code and asked for both. Point 1 is by reading. No limit changes.

**1. The missing mass is now computed before the linear solve instead of after it. That keeps every bit without the key.** `missing_before` is a pure function of `rhs`, `r0` and the reference cell. Between its new and its old place the code of the default does this:

- it sets the largest face area, which was computed further down before, from the same faces in the same order;
- it builds or keeps the preconditioner, which reads the blocks and does not see `rhs` or `r0`;
- it calls `gmres`, which takes `rhs` as a shared reference and changes `x` only. `missing_before` does not read `x`.

Nothing writes to `rhs` or `r0` there. With the key `rhs` is scaled there, and that is why the line had to move up. Without the key no row is multiplied; the only new operation is the division of the watch's rounding threshold by exactly 1, which returns its operand. Row B1 measures the same.

**2. A factor that is 0, negative, subnormal or not finite is replaced by 1.** The solve then sees the rows as they are, as without the key, so the factor itself never brings a zero row, an infinity or a NaN into the system. It falls back rather than refuses, because the momentum diagonal is a number of the running iteration, and no case file can be refused for it beforehand. When it can happen:

- `mean(a_P)` is 0 for a fluid without viscosity at rest. The solver divides by `a_P` in its pressure coefficients before the factor is formed, so such a run has no usable system today either. The fallback does not repair that; it adds no fault of its own.
- `mean(a_P)` is not finite after a run has blown up. The guard ends such a run as it does without the key.
- The largest face area is 0 only on a mesh whose faces all have no area.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Z1 | unit test: the factor for a mean of 0, a negative one, NaN and infinity, and for an area of 0 and infinity | exactly 1 | the lead's message | 1 | exact | code verification |

The decision rule of the registration also needs Z1.

## Addendum 1 (2026-12-27): results; the check of the cause missed, and the key is not delivered

[Run 52140095265](https://github.com/c4ss/rcfd/actions/runs/52140095265) on ubuntu-24.04, on the code of `df5e26300`, 38 minutes. It ended red by U1.

| Row | Measured | Limit | Met |
|---|---|---|---|
| **U1** | **2 of 8** | at least 6 | **missed** |
| S1 | with the key no judged case of the 88 is wrong; the farthest is 6.6e-9 from its reference | 1e-8 | yes |
| S2 | 86 of 88 judged | at least 80 | yes |
| R1 | the 84 and the 149 cases settle, none is told | all | yes |
| A1 | 24 of 24 converge at step 10; at most 3.1e-11 | all; 1e-8 | yes |
| E1, Z1, B1 | pass, the existing tests unedited | pass | yes |
| Mutation | S1 wrong in 16 cases | caught | yes |
| D1 | with the key as default one existing test fails: `cavity-coupled` in `baseline_hashes`, the same 59 steps with another digest | reported | - |
| D1 | GMRES iterations of the 72 boxes that settle either way: 42516 without the key, 50182 with it | reported | - |

**What U1 says.** The eight pairs are the same one-row flow at (500, 1) and at (5, 0.01).

- In four pairs the cells are 0.8 times as high as long. They settle at (500, 1), and even at (5e4, 100), at most 1.7e-14 away, with one GMRES iteration in each step. By the derivation above `1e-3 q` is 37 to 12000 m/s there and they should have blown up. **The derivation is wrong as an ordering.** The table above it held only cells with `a` of 1.5 and 3.
- In the other four, `a` = 2.5, the box blows up at (500, 1) and does not at (5, 0.01). There the units do decide. Two of the four do not count, because their reference still moved by more than 1e-10 of the lid speed. With them U1 would be 4, a miss as well.

So the mixed units explain why the solve stops with the mass balance open. That is not enough for a blow-up: what is left open grows in tall cells and shrinks in flat ones. The registration put this question under "not covered" and said that the repair does not need it. The statement of the cause did need it.

**What may lie behind the growth; an idea after the run, not a result.** On one row the momentum part of the preconditioner is exact, but its pressure part takes the diagonal of the momentum matrix for the whole matrix. The coupling between neighbour cells is `0.9 a^2 / (a^2 + 2)` of the diagonal: 0.22 for `a` 0.8, 0.48 for 1.5, 0.68 for 2.5. One step then corrects the pressure too far, by a share that passes 1 at a coupling of one half. A box with `a` 1.5 did blow up just below that, so the idea is rough at best.

**The cost of the key.** The farthest cases of S1 are the slow flows of a thin fluid (`nu` 5e-4, 0.01 m/s): up to 6.6e-9 with the key, at most 1.8e-11 without it. This is the risk named in the design. The margin to the limit is 1.5, not the 1000 estimated.

**Verdict, by the decision rule: the cause is not shown and the key is not delivered.** The code, the key, its two test files and its documentation are taken out of the branch; commit `df5e26300` holds them. That S1, R1 and A1 hold does not change this. A user with such a box still gets the warning of F-1482, and `solver.pressure_rel_tol = 1e-10` still helps.

**Not proven.** Runs on Windows. Everything under "Not covered" above.

**Existing tests edited:** none. Hosted time: 0.6 of 1.5 job hours.

Size (actual): partial; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1491: partial. One follow-up, in the proposal: F-1602, ADR 1687 (both reserved by the lead).

> ADR 1620, 2026-12-27, partial: solver.coupled_rows = one_unit, which gives the rows of the coupled linear solve one unit, is not delivered. With it 86 of 86 judged boxes, the 24 case files and the 233 cases of F-1485 reach their solution. But the check of the cause missed, 2 of 8 with 6 asked: one-row boxes of flat cells (0.8 high for 1 long) settle without it at any viscosity. Units let the solve stop early; why that grows is not shown. The solver on main is unchanged and warns.
