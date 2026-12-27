# ADR 1617: F-1485 registration: the hold of the mass balance, judged on new shapes

Status: **REGISTERED 2026-12-27, before any run of the new cases.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1485-second-registration.md` ([the brief](briefs/f1485-second-registration.md)). Rules: `docs/process/agent-rules.md`, version 10. It follows [ADR 1613](1613-f1485-registration-the-coupled-solver-holds-the-mass-balance-one-cell-deep.md), whose verdict, "missed, dropped in this form", stands.

Size (agent): done; 0; 0; 0; 20000

## What is known before this

The code is that of commit `55d0fc635`, unchanged by a line. It has been run on 149 boxes, and all results are in ADR 1613: 19 boxes that end wrong on today's code settle with it, 130 keep their bits. **These 149 decide nothing here.** They are run again as a regression.

The new definition below was chosen with those results known. By it the 149 would have passed. That is the reason why only new cases decide.

All 19 had one row of cells, and all were closed, flat, straight and two-dimensional.

## The outcome check

Each case runs 400 iterations with the default settings on today's code (`coupled.rs` of `c9aa5a998`) and on the new code, in the same job, and on each a second time with the linear tolerance 1e-10, the reference. All with the `central` scheme, from rest. Neither code has the change of F-1489.

- A **reference stands** if it is finite, the largest change of the velocity in each of its last ten iterations is at most 1e-10 of its largest speed (cells and boundary), and the solver neither held nor warned in it. Then it is the same calculation on both codes.
- A run **settles** if its reference stands, its velocity, pressure and fluxes are finite after the last iteration, and the velocity of every cell is within 1e-8 of that of the reference, over the largest speed of that.
- A run **says so** if it gives the warning `mass_balance_unsolved`.
- A case whose reference does not stand cannot settle by this definition. It then has to say so. It does not count among the cases that are wrong today.

## The new family

84 cases, all of them count, none run before; no case is added or taken away after a run. `spin`: every side has the velocity `(-y, x)` of a rotation at 1 rad/s. `lid`: the upper side moves along itself at 1 m/s, the others stand. A box is 1 m long before it is turned or skewed; the aspect is the height of a cell over its mean length. `nu` is 500 and 5000 m2/s everywhere. Closed boxes unless said otherwise.

| Group | Shape | Varied, besides `nu` | Cases |
|---|---|---|---|
| N1 | one row of 16 or 40 cells | aspect 1.5, 3, 5; spin, lid | 24 |
| N2 | two or three rows of 16 cells | aspect 2, 4; spin, lid | 16 |
| N3 | one row of 16 cells, aspect 3, stretched along the box | last cell over first 5 and 0.2; spin, lid | 8 |
| N4 | one row of 16 cells, aspect 3 | turned by 30 degrees, or skewed by `x + 0.3 y`; spin, lid | 8 |
| N5 | one row of 16 cells, inflow of 1 m/s on the left, fixed pressure on the right | aspect 1.5, 3; the upper side at rest or moving at 1 m/s | 8 |
| N6 | three-dimensional, walls on all six sides: a plate of 8 by 8 by 1 cells, 1 m square, and a rod of 16 by 1 by 1 cells with a square section | cell depth over cell length 1.5, 3; spin, lid | 16 |
| N7 | one row of 16 cells, aspect 3, under a body force of (1, -9.81) m/s2 | spin, lid | 4 |

The solver refuses none of these shapes by its code (it refuses periodic sides, and an open side without a fixed pressure). It has no refusal for a skewed mesh. Whether the skewed references stand is not known.

**What I expect.** By the cause that amendment 2 of ADR 1613 gives, one row of large cells at a large viscosity fails: most of N1, N3, the turned boxes and N7 today, about 25 to 45 in all; none of N2 and few of N6. For inflow and outflow I have no expectation.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P | cases of the family that do not settle on today's code though their reference stands | at least 10, else the evidence is thin and the item ends partial | the lead's message | 25 to 45 | 2.5 to 4.5 | code verification |
| O1 | every case that settles on today's code: velocity, pressure and fluxes on the new code | equal bits | the acceptance (bit identity) | as stated | exact | code verification |
| O2 | every case on the new code settles or says so | every one | the acceptance | as stated | exact | code verification |
| O3 | the distance of a settled run from its reference | `<= 1e-8` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes; it is part of the definition | 1e-11 | 1000 | code verification |
| O4 | a case that settles on the new code gives no warning | none | the acceptance | as stated | exact | code verification |
| Q | regression: the 149 cases of ADR 1613 with the definition above, O1 to O4; the test S1; the tests of F-1482, unedited | as there; reported, no part of the decision, but a miss is a finding for the lead | ADR 1613 | pass | exact | code verification |
| G | how many are held, how many of the held settle, and the GMRES iterations of a held run over those of its reference | reported | - | all settle; 1 to 2 | none (reported) | code verification |

The mutation of ADR 1613 (the hold without its effect) is run again and has to fail S1.

**Decision rule.** Done if O1 to O4 hold and P is at least 10. If P is below 10 and the rest holds: partial, with the evidence called thin. If one of O1 to O4 misses, the repair is dropped, the warning of F-1482 stays, and no further registration follows for this repair.

A case that says so on the new code is counted and listed: it meets O2, but the repair has not helped it.

**The run** is one job on ubuntu-24.04. The two systems agreed in every verdict of ADR 1613, so Windows is left to the checks of the pull request.

**Not covered.** A turbulence model (refused with `coupled`), the segregated steps, cells of other shapes than hexahedra, viscosities between those of the 149 and these, runs of more than 400 iterations.

## Cost

One job of at most 45 minutes. With the 0.74 used, inside the 4 job hours of F-1485.

## Amendment 1 (2026-12-27, before any run): fluid at rest in the regression

Seven of the 149 cases of row Q are fluid at rest, whose reference has no speed to compare with. For these the scale is 0.1 m/s: the limit of 1e-8 is then 1e-9 m/s, that of ADR 1613, and a reference stands if its last ten changes are at most 1e-11 m/s. The new family has no fluid at rest.

The registered test of ADR 1613 now uses the definition of this record, in the same file as the new family. The solver is not touched.

## Addendum 1 (2026-12-27): results, one case misses, and the repair is dropped

Hosted run 52101810667 on ubuntu-24.04, 2.4 minutes, the solver of commit `55d0fc635` against that of `c9aa5a998`, the tests of `93139728d`.

| Id | Measured | Limit | Met |
|---|---|---|---|
| P | 56 of the 84 cases do not settle on today's code, though their references stand | at least 10 | yes |
| O1 | 28 settle on today's code; all have the same bits on the new code. All 84 references stand and have the same bits on both codes | equal bits | yes |
| **O2** | 83 of 84 settle on the new code. **One neither settles nor says so** | every one | **no** |
| O3 | the 83 settled: at most 3.1e-11 away | 1e-8 | yes |
| O4 | no settled case gives the warning; no case at all does | none | yes |
| Q | the 149 cases of ADR 1613: 130 settle on today's code and keep their bits, the other 19 settle on the new code, no warning; S1 passes; the tests of F-1482 pass, unedited | as there | yes |
| G | 56 of the 84 are held, the same 56 that go wrong today; 55 of them settle. They need 1.06 to 2.56 times the GMRES iterations of their references | reported | - |
| Mutation | the hold without its effect: S1 fails | caught | yes |

**The case that misses:** N1, one row of 40 cells, `H` 0.0375 m (aspect 1.5), `nu` 5000, spin. It is held from iteration 152 and after 400 iterations is 1.8e-6 away from its reference, 180 times the limit. It gives no warning.

**By the decision rule the repair is dropped, the warning of F-1482 stays, and no further registration follows for this repair.** The run is not made longer and the limit is not changed. The code stays on the branch `f1485-hold-mass-balance` and does not go to main.

**What speaks for the repair.** On today's code the 56 cases have blown up, to between 3e75 and 1e104 times the speed of the reference. With the hold 55 of them reach their solution, among them stretched, turned and skewed boxes, rods, boxes under a body force, and rows with inflow and outflow. In 233 cases no run that is right today has changed a bit.

**What speaks against it, besides the miss.** Today's code does tell the case that misses: it blows up to 3.6e78 and gives the warning. With the hold it ends with a small error and gives no warning. For this one box the repair turns a failure that is told into a smaller one that is not.

**Why that case was late** cannot be seen from the log. The cap alone does not explain it: C3a, held only from iteration 233, was at 1.3e-13 after 400. What stands out is that this run used few extra GMRES iterations, 463 against 438 of its reference, where the same box at `nu` 500, held from 87, used 598.

**What I expected and what came.** All of N1, N3, N4, N5 and N7 go wrong today, and the four rods of N6; the plates of N6 and all of N2 settle. So the skewed boxes and the ones with inflow and outflow fail like the closed straight ones. It takes one row of cells with walls on both sides, not a closed box. The text of F-1482 speaks of "a mesh one cell deep", which covers this; its warning came in all 56 cases.

| Group | Cases | Wrong today, all told | Settle with the hold |
|---|---|---|---|
| N1 one row | 24 | 24 | 23 |
| N2 two and three rows | 16 | 0 | 16 |
| N3 stretched | 8 | 8 | 8 |
| N4 turned, skewed | 8 | 8 | 8 |
| N5 inflow and outflow | 8 | 8 | 8 |
| N6 plates | 8 | 0 | 8 |
| N6 rods | 8 | 4 | 8 |
| N7 body force | 4 | 4 | 4 |

**What goes to main** is this record, that of ADR 1613, and the family with the 149 cases as a test of today's code, `crates/rcfd-fv/tests/coupled_shapes_f1485.rs`: every case ends within 1e-8 of its reference or gives the warning. On today's code this held for all 233 in this run. It has a mutation of its own, the watch of F-1482 that never tells.

**A repair different in kind,** proposed as a new item: give the continuity rows the unit of the momentum rows, so that the one norm of the solve sees both from the first iteration. As control C1 of ADR 1608 this brought the first box to 1.3e-13 with nothing else changed. It has been run on that one box only, and it would change the bits of every run of the coupled solver, so it needs a decision about that first.

Hosted time of F-1485: 0.8 of 4 job hours.

Size (actual): partial; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1485: partial. Proposal: `docs/roadmap/proposals/1617-F-1485.json`.

> ADR 1617, 2026-12-27, partial: the repair of the coupled solver on meshes one cell deep is dropped. On 84 new shapes 56 blow up today, all warned; with the hold 55 of them reach their solution and the 28 others keep their bits, but one box ends 1.8e-6 from its solution (limit 1e-8) without a warning. By the registered rule one miss drops it. The solver on main is unchanged and gives the warning of F-1482, which names solver.pressure_rel_tol. The shapes are kept as a test of that.
