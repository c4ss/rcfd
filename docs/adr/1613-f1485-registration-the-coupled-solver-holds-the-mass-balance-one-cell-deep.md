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

## Amendment 2 (2026-12-27, after the first run, before any code)

First run 52084653285, today's code (`c9aa5a998`), ubuntu-24.04.

**The new cases.** One of 41 does not settle: fluid at rest, one row, `H` 1 m, `nu` 1e4. All 41 references settle. That is below the five that this registration asks for, so more cases are registered here.

**G6, chosen by the cause and written down before any of it is run.** The cause needs one row of cells (the ILU of the momentum matrix is then exact) and momentum rows much larger than the continuity rows (a large viscosity). What failed so far had cells 1.6 to 8 times as high as long. The family is the full product of

| Quantity | Values |
|---|---|
| rows | 1, 2 |
| cells along the box, 1 m long | 12, 24 |
| height of a cell over its length | 0.5, 1, 2 |
| `nu` | 200, 2000, 2e4 |
| sides | all four turning (`spin`); the upper one moving (`lid`); the two long ones moving against each other at 1 m/s (`shear`) |

which is 108 cases, none run before. By the cause only the 54 of one row can fail; how many do is not known. The family is run once on today's code, and **all** its members count in O1 to O4 with the 41, also those that settle: 149 cases. No further family is added after this one. If fewer than five of the 149 fail to settle, O2 cannot be tested as registered, and the item goes back to the lead before any code.

**C3 is corrected.** It is no wrong settled flow. At iteration 31 it has settled to rounding (largest change 3.4e-13 m/s); then the change grows by 15 % per iteration, is 7.4e-3 m/s at iteration 200, where the run of ADR 1608 ended, and the speed is 7.3e60 m/s at 400. The premise of D3, a run that stands still at a wrong flow, has no example left.

**D3 is dropped.** As registered it would not have seen C3 either: the missing mass over the speed is above 1e-3 only in the last few of its 50 iterations (2.0e-6 to 1.7e-3). And a message for a run that ends before the divergence shows exists already: the watch of the residuals (F-1315, ADR 1387) warns with `kind = "residual_growth"` when a flow residual has been above ten times its lowest level for 50 iterations, and the end of the run repeats it. It reads the residuals of every steady run. By reading, C3 meets it at about iteration 130, a hundred iterations before the detection of F-1482. That is not measured yet; row C3b does.

**In its place, one rule without a new number:** once the solver holds the mass balance, the same watch goes on. If three bad solves in a row come again, the hold has not helped, and the run gives the warning `mass_balance_unsolved`, once. "Says so" in O2 and O4 now means this warning, or the error of the divergence guard.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P2 | today's code: how many of G6 settle, and their references | reported; at least 5 of the 149 must not settle | this registration | 10 to 40 | none (reported) | code verification |
| C3a | C3 on the new code, 400 iterations (replaces row C3): settles within 1e-8 of the reference | `<= 1e-8` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-11 | 1000 | code verification |
| C3b | C3 as a case file on today's code: with the default residual tolerances; and with tolerances it cannot reach, 200 iterations | the first converges; the second does not, and gives one warning `residual_growth` | the lead's message: a run cut short is not to end without a word | as stated; warned near iteration 130 | exact | code verification |

If C3b gives no such warning, a message for a run cut short is needed, and it is registered by an amendment before the code. No other limit changes. O4 reads: a new case that settles on the new code gives no `mass_balance_unsolved`.

## Amendment 3 (2026-12-27, after the second run, before the run that decides)

Second run 52086428218, today's code, ubuntu-24.04.

**P2.** Four of the 108 cases of G6 do not settle, all with one row of 12 cells twice as high as long: turning sides at `nu` 200, 2000 and 2e4, one side moving at 2000. All 108 references settle. With the case of G3 these are five of 149, exactly the least this registration asks for. O2 is tested by five cases and no more; the result will have to say so.

**C3b.** Cut short at 200 iterations, C3 gives one warning `residual_growth` at iteration 141, as expected, so no message is added. With the default residual tolerances it does **not** converge, against my expectation: it runs on and diverges like the other.

**Why it does not converge, read from the code: another fault.** `res_p` stands at 0.618 from iteration 10 on, while the missing mass falls to 1e-13 and grows again by ten orders. It is the sum of the continuity residuals over half the sum of the absolute face fluxes. In a closed box of one row whose walls do not let anything through, the flux through every face is zero in the solution. So the only flux there is the missing mass itself, and the ratio is a number of order 1 however well the system is solved. The box of S3 converges because its turning sides have a flux. This is no second face of the fault of this item: it does not come from the linear solve, and the repair will not cure it. It does make it visible, since a run that would have ended at iteration 20 goes on until it diverges. Changing the scale of `res_p` could change when other runs end, so it is not touched here. Row C3c tests this reading; a repair is a follow-up for the lead to decide.

**Code.** D2 is that of `0161f4665`, with one difference that follows from amendment 2: the watch goes on during the hold, so the largest speed so far, which enters the rounding floor of D2, goes on too.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C3c | C3 as a case file with `pressure_rel_tol = 1e-10` on today's code, and with the default on the new code: `res_p` and whether it converges | reported | the reading above | not converged, `res_p` of order 1, the velocity at rest | none (reported) | code verification |

No limit is changed.

## Addendum 1 (2026-12-27): results, O1 is missed as registered

Hosted run 52091137439, the code of commit `55d0fc635` against that of `c9aa5a998`, on ubuntu-24.04 and Windows, R2 on ubuntu. The two systems agree in every verdict.

| Id | Measured | Limit | Met |
|---|---|---|---|
| **O1** | 144 of the 149 cases "settle" on the code before by the definition of this record; **14 of them have other bits on the new code**, the other 130 the same. All 149 references have the same bits | equal bits | **no** |
| O2 | the 5 cases that do not settle on the code before all settle | every one | yes |
| O3 | all settled cases with a reference: none above the limit; the 18 held ones that move, at most 5.5e-12 | 1e-8 | yes |
| O4 | no settled case gets the warning | none | yes |
| C3a | 1.4e-13, held from iteration 233 | 1e-8 | yes |
| R1 | S1 1.1e-13; S2 at most 2.6e-11; S3 7.5e-9; C1, the unit tests and all tests of F-1482 pass, unedited; B3 the same bits | as in ADR 1608 | yes |
| R2 | the existing coupled tests and `baseline_hashes`: 65 solvers, none held, none told; pass | pass; none | yes |
| T | refused, with the path `turbulence.model` and the name of the algorithm | refused | yes |
| C3b | see amendment 3 | one warning | the part cut short yes; "the first converges" **no** |
| C3c | the new code: the residual of the velocity falls to 5.5e-16, `res_p` stands at 0.616, not converged; at 1e-10 likewise. Today's code at 1e-10, which amendment 3 also names, was not run | reported | - |
| G | the held runs need 1.0 to 2.0 times the GMRES iterations of the reference | reported | - |
| Mutations | the hold without its effect: S1 fails. That of F-1482: W2 fails | caught | yes |

**By the decision rule the hold is dropped in this form, and F-1485 is not done.** The rule is applied as it was registered.

**What the 14 cases are.** On the code before, their velocity after 400 iterations is 3e77 to 4e78 times the largest speed of the reference away from it, and each of them is warned (`mass_balance_unsolved`). They have blown up. They pass for settled because my definition looks only at the change in the last ten iterations, and that is zero: the run is frozen. Read from the code, not run: at about 1e77 m/s the momentum residual is near 1e154 and its square is beyond the largest number, so the norm is infinite. `gmres` then compares an infinite residual with an infinite allowed one, finds the tolerance met, and returns after 0 iterations with the old state. The size at which the runs stand still agrees with this.

So no case is known that reached its solution before and has other bits now. The definition of "settles" was wrong, and that was found after the run, so it cannot rescue O1 here.

**Every held case,** ubuntu; the last column is the larger of the two systems. The 14 are the "settled" ones, one row each.

| Case | On the code before, after 400 iterations | Held from | On the new code, away from the reference |
|---|---|---|---|
| G2: 8 cells, `H` 0.2 m, `nu` 300, spin, stretched | "settled", 2.2e+78 times away | 19 | 3.1e-13 |
| G2: 8 cells, `H` 0.2 m, `nu` 300, lid, stretched | "settled", 1.1e+78 times away | 5 | 1.7e-13 |
| G1: 8 cells, `H` 1 m, `nu` 1e+04, spin | "settled", 3.3e+77 times away | 10 | 5.3e-14 |
| G2: 8 cells, `H` 0.2 m, `nu` 1e+04, spin, stretched | "settled", 8.4e+77 times away | 23 | 4.2e-14 |
| G1: 8 cells, `H` 1 m, `nu` 1e+04, lid | "settled", 7.6e+77 times away | 4 | 3.0e-13 |
| G2: 8 cells, `H` 0.2 m, `nu` 1e+04, lid, stretched | "settled", 1.9e+78 times away | 5 | 2.2e-13 |
| G3: 8 cells, `H` 1 m, `nu` 1e+04, at rest | did not settle | 4 | at rest |
| G6: 12 cells, `H` 0.1667 m, `nu` 200, spin | did not settle | 20 | 1.0e-12 |
| G6: 12 cells, `H` 0.1667 m, `nu` 200, lid | "settled", 1.2e+78 times away | 4 | 5.7e-13 |
| G6: 12 cells, `H` 0.1667 m, `nu` 2000, spin | did not settle | 24 | 9.1e-13 |
| G6: 12 cells, `H` 0.1667 m, `nu` 2000, lid | did not settle | 4 | 4.7e-13 |
| G6: 12 cells, `H` 0.1667 m, `nu` 2e+04, spin | did not settle | 28 | 1.7e-12 |
| G6: 12 cells, `H` 0.1667 m, `nu` 2e+04, lid | "settled", 1.2e+78 times away | 4 | 2.4e-13 |
| G6: 24 cells, `H` 0.08333 m, `nu` 200, spin | "settled", 1.6e+78 times away | 21 | 3.5e-12 |
| G6: 24 cells, `H` 0.08333 m, `nu` 200, lid | "settled", 1.9e+78 times away | 4 | 5.5e-12 |
| G6: 24 cells, `H` 0.08333 m, `nu` 2000, spin | "settled", 3.5e+78 times away | 24 | 4.1e-12 |
| G6: 24 cells, `H` 0.08333 m, `nu` 2000, lid | "settled", 1.6e+78 times away | 4 | 1.5e-12 |
| G6: 24 cells, `H` 0.08333 m, `nu` 2e+04, spin | "settled", 1.9e+78 times away | 28 | 2.4e-12 |
| G6: 24 cells, `H` 0.08333 m, `nu` 2e+04, lid | "settled", 2.0e+78 times away | 4 | 2.1e-12 |

**Corrections that follow.** Row P and row P2 used the same definition. "One of 41" and "four of 108" are the cases still moving at iteration 400; those that did not reach their solution are 7 of 41 and 12 of 108, all with one row of cells. The other 130 cases reach it on both codes with the same bits.

**Two other faults seen here,** neither touched:

- `res_p` cannot fall in a closed box of one row without flux (amendment 3), so such a case file does not converge although its velocity stands still. C3c supports the reading.
- `gmres` reports an infinite residual as converged, so a run that has blown up can look as if it stood still.

**For the lead to decide.** The code stays on this branch, not merged, without a pull request. Either the item ends with the warning of F-1482, or the same code is judged again by a new registration. That would say that a run settles only if it also ends within 1e-8 of a reference that settles, would name these 149 cases as seen, and would decide on new ones only. Taking the hold on the evidence above, by reading O1 differently after the run, is not proposed.

Hosted time: 0.7 of 4 job hours.

Size (actual): partial; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1485: partial, not merged. No proposal is filed before the lead has decided.

> ADR 1613, 2026-12-27, partial: with the hold all 19 boxes one cell deep that had not reached their solution (of 149) settle to it, and the 130 others keep their bits. The registered check of equal bits is missed all the same: 14 of the 19 had blown up to 1e78 m/s and stood still there, which the registered definition counts as settled. By the rule the hold is dropped in this form; a new registration with a right definition and new cases would have to decide.
