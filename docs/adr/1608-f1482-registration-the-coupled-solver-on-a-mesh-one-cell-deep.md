# ADR 1608: F-1482 registration: the coupled solver on a mesh one cell deep

Status: **REGISTERED 2026-12-27, written before any code of F-1482 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1482-coupled-one-cell-deep.md` ([the brief](briefs/f1482-coupled-one-cell-deep.md)). Rules: `docs/process/agent-rules.md`, version 10. The fault was found in [ADR 1583](1583-f1447-registration-the-wall-shear-of-skewed-wall-cells.md) (ADR 1583, table 2, row "flat box").

Size (agent): done; 0; 0; 0; 96000

## The case

Box F: 8 cells by 1, 1 m by 0.2 m, closed, every side turning at 1 rad/s about the middle of the left side, `nu` 1000, `central`, `alpha_u` 0.9, from rest. The exact flow is that rotation. After 200 iterations the velocity is 1e28 m/s with the default linear tolerance.

## The cause I expect, read from the code and not yet run

GMRES stops when **one** norm over all rows has fallen by the tolerance. The momentum rows have the unit m^4/s^2 and the size `a_P du`, which grows with the viscosity; the continuity rows have m^3/s and the size `A du`. Here the first are about `a_P/A`, some thousand times, larger. On one row of cells the momentum matrix is tridiagonal, so its ILU(0) is exact and the first GMRES iterations remove the momentum residual alone. The norm has then fallen by 1e-3 and the solve stops with the continuity rows unsolved. What is left there is a velocity error of the order of the last change or more; the relaxation puts it into the next right-hand side, and it grows. With more rows the ILU is not exact, both parts fall together, and the solve goes on for long enough.

If the run does not confirm this, the cause is named by an amendment before any repair is accepted.

## Design

**D1. When it acts.** After each solve the largest continuity residual `c1` of a cell, divided by the largest face area `A` (that is `IterationInfo::continuity`, in m/s), is compared with the largest speed `U` of cells and boundary, and with the same residual `c0` before the solve. A solve is **bad** if `c1 > c0` and `c1/A > 0.1 U`: it has made the mass balance worse, and the mass that is missing is a tenth of the flow. After **three bad solves in a row** the solver holds the continuity rows for the rest of the run. Until then nothing but these numbers is computed, so every run without three such solves in a row keeps its bits by construction.

**D2. What it does then.** After the usual solve GMRES goes on from its result, with the same tolerance, until `c1 <= tol_rel max(c0, A du)`, with `du` the change of the velocity in this iteration, or until `max_iter` GMRES iterations in all. That is the tolerance asked for, applied to the continuity rows by themselves. The solved system, the outer iteration and the settings stay.

**D3.** Not with `segregated` set (ADR 1097), whose tolerance and acceleration are its own. No key, no changed default, no warning: the run settles, and the documentation says what happens.

## Checks

`crates/rcfd-fv/tests/coupled_one_cell_f1482.rs` and `crates/rcfd-api/tests/coupled_one_cell_f1482.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D | the code before, F: the divergence, and in each solve the residuals of both kinds of rows before and after | reported | the brief | as above | none (reported) | code verification |
| C1 | **control of the cause**: the code before, F, tolerance 1e-3, the continuity rows multiplied by the one number `mean(a_P)/A` that gives them the unit of the momentum rows; nothing else changed (a scratch copy) | the velocity after 200 iterations against that with 1e-10, relative `<= 1e-8` | the acceptance; [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-11 | 1000 | code verification |
| C2 | the code before, F with `nu` 1, 10, 100, 1000 and with 2 rows | reported: diverges or not | - | the box with small `nu` converges | none (reported) | code verification |
| S1 | F at the default settings, 200 iterations, against the run with the tolerance 1e-10, relative | `<= 1e-8` | the acceptance; tolerances.md, as C1 | 1e-11 | 1000 | code verification |
| S2 | S1 for a box with one moving side, for the wedge of ADR 1583, and for F 40 cells long | `<= 1e-8` | as S1 | 1e-11 | 1000 | code verification |
| S3 | F from a case file with `algorithm = "coupled"` and no other solver key but the scheme and the number of iterations | ends as converged; the velocity within 1e-6 of that with `pressure_rel_tol = 1e-10`, relative to its largest | the acceptance; the tolerances of the case file | 1e-8 | 100 | code verification |
| B1 | which runs of today would act: the existing tests that build a coupled solver, with a scratch print of `c0`, `c1`, `U` in every solve | the solver never holds in a run that converges; the largest number of bad solves in a row in these runs `<= 1` | the acceptance | 0 | exact | unchanged default output |
| B2 | those tests and `baseline_hashes`, unedited; the ones that fail on main fail in the same way | pass | rule 3 | pass | exact | unchanged default output |
| B3 | a case that converges today (a cavity, a channel, F with 2 rows): bits of velocity, pressure and flux against the code before | equal | the acceptance | equal | exact | unchanged default output |

S and B3 run on ubuntu-24.04 and Windows, the others on ubuntu-24.04.

**Mutation,** committed: the solver never holds. S1 must fail.

**Decision rule.** Done if C1, S1, S2, S3, B1, B2 and B3 hold and the mutation is caught. If B1 or B3 misses, the repair is not accepted, whatever S1 says; the fallback is a warning in the run that names `solver.pressure_rel_tol`, by an amendment that first lists the catalogue entries and the existing tests it needs. The numbers of D1 (0.1 and three) may be changed only by an amendment before the run that tests them, and only so that it acts later.

**Not covered.** Runs that diverge for another reason. Turbulent flow, solids and open boundaries on one row of cells. A run that converges slowly today because of the same cause without diverging: it stays as it is.

## Cost

About 1.5 of 4 job hours, my own bound; the lead gave none.

## Amendment 1 (2026-12-27, after the first run, before the run it describes)

First run 52074440831: every row with a limit holds on both systems (numbers in the addendum). C1 1.3e-13; no existing test has a bad solve. Two things in it are not good enough, and one wish of the lead is added.

**D1 acts later still.** B1 found one test, `b1_hydrostatic`, with 412 solves that made the mass balance worse and left between 0.1 % and 10 % of the "flow" missing: there the fluid is at rest and the flow is rounding. The limit of 10 % was not reached, but another case at rest could reach it, and would lose its bits. Two conditions are added, so the solver can only hold later than before: `U` is the largest speed **so far** in the run, not the present one; and `c1` must be above `1e-8` of the largest sum of the absolute terms in a continuity row, below which it is rounding and not an unsolved equation (1e-8 is about the square root of the machine precision).

**D2 stops at rounding.** In S2 the held solver spent 70 000 GMRES iterations in 200 outer ones: once the flow had settled, `du` was rounding and the condition could not be met. The solve now also ends when `c1` is at most `1e-14 U A`, or when a further GMRES solve does not halve it.

**The user is told.** At the iteration from which the solver holds, the run gives one `warning` with `kind = "continuity_held"`, the iteration, and the setting that makes it unnecessary, `solver.pressure_rel_tol`. A run that does not hold gives none, so no byte of it changes.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B4 | fluid at rest under a body force, in a closed box of 1 and of 8 rows, `nu` 1000 and 0.01: the solver never holds; bits against the code before | none; equal | the acceptance | as stated | exact | unchanged default output |
| W1 | the case of S3 gives exactly one such warning, which names `solver.pressure_rel_tol`; the same case at 1e-10 gives none | exact | the lead's message | as stated | exact | code verification |
| C3 | F with one moving side at `nu` 100, which does not blow up on the code before but stays 4e-3 away: what the new code does | reported | C2 of the first run | - | none (reported) | code verification |

C1 and the rule of B1 (at most one bad solve in a row, here for the cases of B3 and B4) become assertions of the unit tests of `coupled.rs`. All rows run again, with the GMRES iterations of S1 and S2 reported. No limit is changed.
