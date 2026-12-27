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

## Amendment 2 (2026-12-27, after the second run, before the run it describes): the repair is dropped for the warning

Second run 52077301240. S1, S2, S3, C1, B1, B2, B3 and W1 hold on both systems and the mutation is caught. **B4 misses** in its first case, fluid at rest in one row of cells at `nu` 1000: the solver holds from iteration 6, on both systems. The test stopped there, so the other three cases of B4 were not measured on the new code.

**What B4 shows.** The check compared what was registered, and the repair did act on fluid at rest. The check is not at fault, so its limit and its text stay. What was wrong is my premise that no solve is at fault there: on the code before, this box does not stay at rest. Its largest speed after 200 iterations is 3.3e30 m/s, from rounding alone, which is the fault of this item; with the repair it was 1.6e-13 m/s. The other three stay below 2e-12 m/s on the code before. So the miss does not show a case that converges today and lost its bits. It does show that the repair acts in a case I had registered as one where it must not, and it is not accepted. D1 is not tuned to pass B4.

**The fallback.** D2 is removed: no solve, setting or default differs from the code before in any run. D1 stays, with its numbers of amendment 1, and only decides about a message. At the third bad solve in a row the run gives one `warning` with `kind = "mass_balance_unsolved"`, the `iteration`, the `tolerance`, and a message that names `solver.pressure_rel_tol` and the value 1e-10.

**What a warning needs elsewhere.**

- Catalogue: none. The error catalogue (`help.errors`) has a line for each JSON-RPC error code; a run's `warning` event has a kind and its own text, and the kinds `pressure_mode`, `residual_growth` and `restart_state_missing` have no line in it either. The error walk of the Studio goes through those codes and is not touched. No case key is new, so the Studio inventory stays.
- Existing tests: none needs a line. The probe of B1 found no bad solve in a row in any of the 49 coupled solvers of the existing tests, so none of them gets the warning.
- Documents: `docs/case-schema.md` and `docs/run-control.md`.

**Checks of the fallback.** C1, B1, B2 and B3 stay as registered. S1, S2 and S3 fall away with the repair; their boxes are used in W1 and W2.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| W1 | the case file of S3: exactly one such warning, naming `solver.pressure_rel_tol`; at 1e-10 it converges and gives none | exact | the acceptance | as stated | exact | code verification |
| W2 | the four boxes of S1 and S2: warned at the default tolerance, and rightly: after 200 iterations the velocity is more than 1e-3 from that at 1e-10, relative (or no number); at 1e-10 no warning | exact; `> 1e-3` | the acceptance; 1e-3 is the default tolerance | warned at 85, 6, 17 and 9; above 1 | 1000 | code verification |
| W3 | no false warning: the cases of B3, and the three boxes of B4 that stay at rest | none | the acceptance | none | exact | code verification |
| W4 | the box of B4 that does not stay at rest (one row, `nu` 1000) is warned | exact | the evidence above | iteration 5 | exact | code verification |
| B5 | bits of all cases of B3 and B4 against the code before | equal | the acceptance | equal, by construction | exact | unchanged default output |
| C3 | as in amendment 1: the box at `nu` 100 that stays 4e-3 away | reported | - | no warning | none (reported) | code verification |

**Mutation:** the warning is never recorded; W2 must fail. **Decision rule:** done by the warning if C1, B1, B2, B3, B5 and W1 to W4 hold and the mutation is caught; a miss is reported and the item stays open. This is the last run of this step.

## Decision of the lead (2026-12-27, while the third run was going)

F-1482 ends with the warning, by the rule as registered. The repair is not kept here on evidence read after the miss. It becomes its own item, F-1485 "The coupled solver holds the mass balance on meshes one cell deep", with ADR 1613, which depends on F-1482. What that registration has to hold:

- It is written before any new run, and says openly that it starts from the code of commit `0161f4665` and from numbers already seen, those of this record.
- The premise that no solve is at fault in fluid at rest is replaced by a check on the outcome. Every case that settles today keeps every bit. Every case that does not settle today may change, and must then settle or say that it did not.
- New cases, not seen before, decide it, and not only those of this record: other viscosities, aspect ratios and numbers of rows, a stretched mesh, the three boxes that B4 did not reach, and one with turbulence.
- C3 is part of the acceptance (one row, one side moving, `nu` 100, 3.9e-3 from its solution without a word): it reaches its solution or is reported. A wrong answer without a word is worse than a divergence.

**The gap that F-1482 leaves:** C3 gives no warning. The detection acts only when more than a tenth of the flow is missing and has grown in three solves in a row; which part of that C3 does not meet was not measured.

## Amendment 3 (2026-12-27, after the third run, before the checks it describes): a fault of the unit test of B1

Third run 52080745282. Every row of amendment 2 that ran holds (addendum 1). Red on both systems is the unit test `runs_that_converge_have_no_bad_solves_in_a_row`: it stops while it **builds** its fourth box, with "an open boundary (velocity not prescribed) needs a fixed pressure for the coupled solver". It solved nothing there, so this is no bad streak in a converging case. The three boxes before it have a longest streak of 0.

**The fault is the test's, and does not come from removing the repair.** Its boxes at rest were given no velocity on their sides, so they were never closed. The test was written for the second run, but there the failure of B4 ended the step before the unit tests began, so they ran for the first time in the third run. The C1 of the second run is that of the scratch copy, and its B1 is that of the probe of the existing tests; both stand.

**Repair.** The sides of the boxes at rest get the velocity zero. One of these boxes, one row at `nu` 1000, is no run that converges: it is the box of W4, which has to be warned. It is taken out of this list, and the three boxes of W3 that stay at rest are in it: one row at `nu` 0.01, and eight rows at 1000 and 0.01. The limit stays: at most one bad solve in a row. The solver is not touched.

**The run** is that of the pull request's own checks, on ubuntu-24.04 (`cargo test --workspace --lib`). If the test is red there because of a streak, B1 is missed and F-1482 is not done.

## Addendum 1 (2026-12-27): results

Hosted runs 52074440831, 52077301240 and 52080745282; run 52077243611 was cancelled for a wrong test filter. ubuntu-24.04 and Windows, B1 and B2 on ubuntu. The numbers are those of the third run, the code with the warning, unless a row says otherwise.

| Id | Measured | Limit | Met |
|---|---|---|---|
| D | the code before, F: 1.3e28 m/s after 200 iterations; one GMRES iteration removes the momentum residual and leaves the continuity rows unsolved | reported | - |
| C1 | 1.3e-13 with the continuity rows in the unit of the momentum rows and nothing else changed: **this is the cause** | 1e-8 | yes |
| C2 | first run, the code before: turning sides settle at `nu` 1 and 10 and diverge at 100 and 1000; two rows settle | reported | - |
| W1 | one warning, at iteration 84, naming `solver.pressure_rel_tol`; at 1e-10 converged after 11 iterations, no warning | exact | yes |
| W2 | warned at iterations 84, 5, 16 and 8; the velocities are then 1e28 to 1e78 times away after 200; at 1e-10 no warning | exact; above 1e-3 | yes |
| W3 | cavity, channel, two rows, and the three boxes that stay at rest (at most 1.0e-12 m/s): no warning | none | yes |
| W4 | fluid at rest in one row at `nu` 1000 (3.3e30 m/s after 200 iterations): warned at iteration 5 | exact | yes |
| B1, existing tests | 49 coupled solvers, longest streak of bad solves 0 | at most 1 | yes |
| B1, unit test | not measured in the third run (amendment 3) | at most 1 | the pull request's checks decide |
| B2 | the existing coupled tests and `baseline_hashes`, unedited: pass | pass | yes |
| B3, B5 | the 7 digests of the code before, on each system | equal | yes |
| C3 | 3.9e-3 from its solution, no warning | reported | - |
| Mutation | without the record of the warning W2 fails | caught | yes |
| S1, S2, S3 | with the repair, second run: 1.1e-13, at most 2.6e-11, 7.5e-9; removed with it | 1e-8, 1e-8, 1e-6 | yes, then |
| **B4** | **the repair acted on fluid at rest (second run)** | never | **missed**: the repair was dropped |

On the code before the test of W4 fails in the third run, as it must: that code has no warning. It fails nowhere else.

**The verdict is done by the warning,** once the checks of the pull request pass, the unit test of B1 among them. The acceptance allows a warning that names the setting; the box does not settle at the default settings.

**Not proven, not covered.** C3: a run that ends on a wrong flow without growing is not told so. Turbulent flow, solids and open boundaries on one row of cells were not run. The warning does not act with `segregated`.

**Existing tests edited:** none, and none needs it. Hosted time: 1.7 of 4 job hours.

Size (actual): done; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1482: done. Follow-up F-1485, ADR 1613 (both reserved by the lead), in the proposal.

> ADR 1608, 2026-12-27, done by a warning: on a closed mesh one cell deep with a large viscosity the coupled solve met its default tolerance by the momentum rows alone, and the run diverged. It now gives one warning that names solver.pressure_rel_tol; no run changes a bit. A repair of the solve settled these boxes but also acted on fluid at rest, against the registration, and is F-1485. Not covered: a box that ends 4e-3 from its solution without growing gets no warning.

## Amendment 4 (2026-12-27, before the checks of the pull request that it describes): the tests state the lasting property

The tests of W1, W2 and W4 said that these boxes go wrong today. F-1485 is to repair them, and would then have to edit tests that pin a defect. The files are new and not merged, so they now state what has to hold with and without that repair. The lead asked for this. **No limit moves,** and nothing new is allowed: the two outcomes below are the two that S1 to S3 and W1 to W4 already registered.

- **W2, four boxes:** a box either settles within 1e-8 of the run at 1e-10 (the limit of S1 and S2) and is not told, or it is told and is more than 1e-3 away, or no number (the limit of W2). Anything else fails, also a box between the two limits. The test prints which of the two happened. At 1e-10 it is never told.
- **W1, the case file:** it either converges within 1e-6 of the run at 1e-10 (the limit of S3) without the warning, or it does not converge and gives exactly one, naming the setting. It prints which.
- **W4, one row at rest at `nu` 1000:** it is told if and only if it moves (more than 1e-3 m/s). The other three boxes stay at rest and are not told, as before.
- **That the detection works at all** is now also a unit test of its own, `the_watch_tells_at_the_third_bad_solve`: a given sequence of solves with a mass balance that gets worse is told at the third, and sequences that miss one condition each are not. It does not depend on how any box behaves. For it the three conditions of D1 move, unchanged, from the iteration into a small structure; the solve is not touched.

**What is lost.** That these boxes are told today is no longer asserted in them, but it follows: today they do not settle, and a box that does not settle has to be told. With the planted fault they are not told, and W2 fails as before.

## Addendum 2 (2026-12-27): correction, C3 is a slow divergence and no wrong settled flow

Written on the branch of F-1485, after its first run 52084653285 (row P of [ADR 1613](1613-f1485-registration-the-coupled-solver-holds-the-mass-balance-one-cell-deep.md)). This record, `docs/case-schema.md` and the note in the proposal of F-1482 say that the box of C3 (one row, one side moving, `nu` 100) stays or ends 4e-3 from its solution without growing. That is wrong. The box had only been run for 200 iterations.

- It settles first: at iteration 31 the largest change is 3.4e-13 m/s.
- From there the change grows by 15 % per iteration, out of rounding, as in F. At iteration 200 it is 7.4e-3 m/s, and the velocity is 3.9e-3 away: a divergence cut short.
- At iteration 232 the run is warned. At 400 the speed is 7.3e60 m/s.

So the detection of F-1482 does cover this box, and the gap is a different one: a run that ends before a tenth of the flow is missing has not been warned by it. No measured number, limit or verdict of this record changes.
