# ADR 1613: F-1485 registration: the coupled solver holds the mass balance on meshes one cell deep

Status: **REGISTERED 2026-12-27, before any code and any run of F-1485.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1485-coupled-hold-mass-balance.md` ([the brief](briefs/f1485-coupled-hold-mass-balance.md)). Rules: `docs/process/agent-rules.md`, version 10. It follows [ADR 1608](1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md), whose branch it is based on.

Size (agent): partial; 0; 0; 1; 78000

## What is not new here

This does not start from nothing. The repair is that of commit `0161f4665`, written and run twice for F-1482, and dropped there because it acted on fluid at rest; amendment 2 of ADR 1608 has the reasons. These numbers of it were known before this text was written, so none of them decides anything here:

- F at `nu` 1000 settles to 1.1e-13, three other boxes to at most 2.6e-11, the case file to 7.5e-9. It holds from iterations 85, 6, 17 and 9.
- Fluid at rest in one row at `nu` 1000, which reaches 3.3e30 m/s today, is held from iteration 6 and ends at 1.6e-13 m/s.
- The cavity, the channel and the box of two rows keep their bits; the 49 coupled solvers of the existing tests have no bad solve in a row.
- **C3**: one row, one side moving, `nu` 100, ends 3.9e-3 of the wall speed from its solution, is never held, and nothing is said. After 200 iterations the velocity still changes by 7.4e-3 m/s per iteration.

The wrong premise of ADR 1608, that no solve is at fault in fluid at rest, is replaced by a check on the outcome.

## Design

**D1, D2. The hold,** as in `0161f4665`, with its numbers unchanged: after three bad solves in a row, as D1 and amendment 1 of ADR 1608 define them, each linear solve goes on until the continuity rows have the tolerance by themselves or are at rounding. The warning `mass_balance_unsolved` of F-1482 stays, once, and its text says that the solver holds the mass balance from there on.

**D3. A run that does not settle says so.** The hold cannot see C3: nothing grows there. When a coupled run ends at its last iteration without having converged, the run looks at its last 50 iterations. If in each of them the mass missing after the solve, over the largest face area, is above the linear tolerance times the largest speed, and the largest change of the velocity in the second 25 is more than half of that in the first 25, it gives one warning of the kind `mass_balance_unsolved` that says that the run has not settled and names `solver.pressure_rel_tol`. It is a message at the end and changes no bit of any run. A run shorter than 50 iterations gives none.

Whether C3 meets these two conditions is **not known**: its missing mass was never printed. I estimate about 5e-3 against a threshold of 1e-3. The first run measures it (row P). If C3 does not meet them, D3 is changed by an amendment before the run that decides, and that amendment may use C3 and the cases of ADR 1608 only, not the new cases.

**D4.** Not with `segregated`. No key and no changed default.

## The outcome check

Every case runs 400 iterations with the default settings on the code before (the tip of F-1482) and on the new code, in the same job, and a third time on the code before with the linear tolerance 1e-10, the reference.

- A run **settles** if the largest change of the velocity in each of its last ten iterations is at most 1e-10 of the largest speed of the reference in the cells and on the walls, or, for fluid at rest, if its speed stays below 1e-9 m/s.
- A run **says so** if it gives the warning of D3, or ends with the error of the divergence guard. The warning at the start of the hold does not count: it does not say how the run ended.

**New cases, none of them run before.** Boxes of 8 cells by the rows given, 1 m long and `H` high, `central`, from rest, `spin` = all sides turning at 1 rad/s, `lid` = the upper side moving at 1 m/s.

| Group | Cases | Number |
|---|---|---|
| G1 | `nu` 30, 300, 1e4; `H` 0.02 and 1 m; 1 and 3 rows; spin and lid | 24 |
| G2 | one row, `H` 0.2 m, cells stretched along x with the ratio 10 from the first to the last; `nu` 30, 300, 1e4; spin and lid | 6 |
| G3 | fluid at rest under the body force of B4, one row, `H` 0.02 and 1 m, `nu` 30 and 1e4 | 4 |
| G4 | the three boxes at rest that B4 did not reach on the repaired code: one row at `nu` 0.01, eight rows at 1000 and 0.01. Their numbers on the code before are known, those on the new code are not | 3 |
| G5 | a turbulent viscosity: one and three rows, lid, `nu` 0.01, and on each face a fixed eddy viscosity `l^2 (1 m/s)/H` with `l` 0.41 times the distance to the nearer of the two long sides, scaled by 1 and by 1e4 | 4 |

**G5 is not a turbulence model.** `solver.algorithm = "coupled"` refuses every turbulence model by name (the case check: "laminar flow of a constant-property fluid only"), so no turbulent case can be run with it. The solver itself takes a viscosity per face, and that is how a model would act on it. Whether this answers the lead's "one with turbulence" is the lead's to say; the refusal is shown beside it (row T).

## Checks

`crates/rcfd-fv/tests/coupled_hold_f1485.rs`, `crates/rcfd-api/tests/coupled_hold_f1485.rs`, and the unit tests of ADR 1608.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P | the code before, C3: missing mass, largest speed and change of the velocity in each iteration; how many of the 41 new cases settle | reported | the brief | about 5e-3 | none (reported) | code verification |
| O1 | each new case that settles on the code before: velocity, pressure and flux on the new code | equal bits | the acceptance | equal | exact | unchanged default output |
| O2 | each new case that does not settle on the code before: on the new code it settles or says so | every one | the acceptance | every one | exact | code verification |
| O3 | each new case that settles on the new code and whose reference settles: velocity against the reference, relative to its largest speed; at rest, the speed | `<= 1e-8`; below 1e-9 m/s | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-10 | 100 | code verification |
| O4 | a new case that settles on the new code gives no warning of D3 | none | the acceptance | none | exact | code verification |
| C3 | the box of ADR 1608 at `nu` 100, one side moving: it settles within 1e-8 of the reference, or says so | one of the two | the acceptance | says so | exact | code verification |
| R1 | S1, S2, S3, C1, B3 and the unit test of B1 of ADR 1608, as registered there; seen before, a check against loss only | as there | tables of ADR 1608 | as above | as there | code verification |
| R2 | the existing coupled tests and `baseline_hashes`; the probe of B1: no hold and no warning of D3 in them | pass; none | rule 3 | pass | exact | unchanged default output |
| T | a case file with `coupled` and a turbulence model is refused by name | refused | the case check of today | refused | exact | code verification |
| G | GMRES iterations of the held runs against those of the reference | reported | - | up to twice | none (reported) | code verification |

O1 to O4 and C3 run on ubuntu-24.04 and Windows, the others on ubuntu-24.04. If the reference of a case does not settle, O3 does not apply to it, and the case is listed.

**At least five** of the 41 new cases must not settle on the code before; otherwise O2 has tested too little, and more cases are registered by an amendment before they are run.

**Mutation,** committed: the solver never holds. The test of S1 must fail.

**Decision rule.** Done if O1 to O4, C3, R1, R2 and T hold, at least five cases tested O2, and the mutation is caught. A miss of O1 drops the hold for good in this form; D3 may then stay alone, as a message, if O4 and C3 hold. A miss of O2, O3 or O4 leaves the item open, with the cases named. No number of D1, D2 or D3 is changed after a new case has been seen.

## A question for the maintainer, before the code can land

F-1482 is to land first, and its tests say that these boxes still go wrong. With the hold they no longer do. Two assertions in `crates/rcfd-fv/tests/coupled_one_cell_f1482.rs` would then fail and would have to change:

- line 78, `assert!(far.is_nan() || far > 1e-3, ...)`: the run at the default tolerance ends far from the reference;
- line 152, the first entry `(true, true)`: fluid at rest in one row at `nu` 1000 is warned **and** moves. It would become `(true, false)`.

The warning itself stays, so the other assertions hold. Nothing is edited without that approval. Recommendation: approve both once O1 to O4 hold. Until then R2 lists these two tests as the only expected failures.

## Not covered

A real turbulence model, solids and open boundaries on one row of cells; a run that settles on a wrong flow; a run that the user stops, or one shorter than 50 iterations.

## Cost

About 1.5 of 4 job hours, in two runs: P, then the decision. My own bound; the lead gave none.

## Amendment 1 (2026-12-27, before any code and any run)

**Turbulence.** The lead has answered: the fixed eddy viscosities of G5 and the check of the refusal (row T) are enough for "one with turbulence", since `coupled` refuses every turbulence model. G5 has `H` 0.2 m.

**The question for the maintainer falls away.** Amendment 4 of ADR 1608 changed the tests of F-1482, which are new and not merged, so that they state what has to hold with and without this repair: a box settles to its solution without the warning, or does not settle and gives exactly one. F-1485 edits none of them, and R2 has no expected failure.

**The start of the hold is silent.** The registration kept the warning `mass_balance_unsolved` at the start of the hold. By the property above a run that settles must not give it. So the hold is only recorded in the solver, and the one warning of this kind is that of D3, at the end of a run that has not settled; it says from which iteration the solver held the mass balance, if it did. A run that the divergence guard ends has the guard's error.

**The first run (row P)** is on ubuntu-24.04, on the code of commit `c9aa5a998`. For C3 and the boxes of ADR 1608 it prints what D3 looks at. For the 41 new cases it prints only whether the run and its reference settle, so that D3 cannot be fitted to them. A largest change of the velocity is that of any component, as the solver records it.

No limit is changed.
