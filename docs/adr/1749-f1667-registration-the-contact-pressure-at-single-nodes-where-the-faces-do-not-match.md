# ADR 1749: F-1667 registration: the contact pressure at single nodes where the faces do not match

Status: **REGISTERED 2026-12-31: the trial that looks for the cause, before any code of it and before any run.** The way to repair it is decided and registered by an amendment after the trial. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1667-contact-points.md` ([the brief](briefs/f1667-contact-points.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1672 ([ADR 1754](1754-f1672-registration-tightening-and-loads-share-one-condensation.md)), which holds the trial branch of the solid items.

Size (agent): done; 0; 0; 0; 151481

## The problem

C5 of [ADR 1732](1732-f1651-registration-a-solid-case-says-when-it-leaves-out-nodes-of-its-mesh-file.md) is a press fit of a shaft in a ring, 32 cells round the quarter, 2 cells along the axis of the shaft on 1 of the ring. The worst nodal pressure is 7.9 % off the closed form (limit 5 %), the mean 5e-6. On the same geometry the worst node is 1.3 % to 8 % off by the order of the nodes in the cells alone. Where the faces match it is 0.6 %.

Read in the code: a contact of second-order faces gives each node of the first surface the average of the gap over its faces, `int Phi_a g dA / int Phi_a dA`, summed with nine points per triangle. The points are those of a square with one side pressed to a corner, so they lie closer to one corner than to the two others. Where a face of the first surface lies over a border between two faces of the other body, the gap and the shape functions opposite have a kink inside it, which nine points see badly.

## The trial

By hand with a local program whose rule is switched, not committed. The cases:

- **C5**, as in ADR 1732, and **C6** (2 cells along the axis on 2).
- Each in five orders: as the test writes the cells, and four in which the nodes of every tetrahedron of both bodies are listed in an even permutation drawn at random (seeds 1 to 4). Geometry, cells and faces are the same.

Four rules on each triangle of the first surface:

| Rule | Points |
|---|---|
| today | the nine points of the load rule |
| alike | 12 points that treat the corners alike, exact to degree 6: two sets of three and one of six, their places and weights solved from the integrals of the monomials |
| many | the triangle in 8 x 8 equal ones, the nine points in each: 576 |
| cut | today's nine points where the whole triangle lies opposite one face; else the triangle in four equal ones, and so on, four times at most |

Reported for each: the lowest and the highest nodal pressure against the closed form, the largest difference of a nodal pressure between two orders, the mean, the points and the time.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | the rule is the cause: with "many", the worst node of C5 in every order | `<= 2 %` | 2.5 times under the limit of C5, 4 times under the miss | 1 %, 0.6 % where the faces match | 2 | solution verification |
| R2 | and the largest difference of a nodal pressure of C5 between two orders with "many" | `<= 0.5 %` of the closed form | small beside R1 | 0.2 % | 2.5 | solution verification |

If R1 or R2 misses, the rule is not the cause or not the only one. The record then says so with the numbers, and the item ends there.

If both hold, the way is the cheapest of "alike" and "cut" that brings every node of C5 in all five orders within half its limit, 2.5 %; if neither does, "many" with the fewest divisions that do. The amendment registers its checks: C5, the spread between orders, the mean pressures of ADR 1677 and ADR 1732, a fit whose faces match, the time, the bits of today without the setting, a planted fault.

**The default.** Existing results keep every byte. Whether the repaired rule becomes the default is for the maintainer; this item delivers it as a setting.

## Addendum 1 (2026-12-31): the trial, by hand (Windows, 4 threads, bodies condensed)

| Rule | C5, worst node over the five orders | C5, largest difference between two orders | C6, worst node | C6, difference | C5, seconds |
|---|---|---|---|---|---|
| today, 9 points | 8.2 % | 8.7 % | 0.60 % | 4e-6 | 1.2 to 1.3 |
| alike, 12 points | **0.65 %** | **1e-11** | 0.60 % | 8e-12 | 1.2 to 1.4 |
| cut, 9 points in each piece | 0.63 % | 0.04 % | 0.64 % | 0.14 % | 14 to 16 |
| many, 576 points | 0.67 % | 0.14 % | 0.60 % | 0.10 % | 26 to 27 |

- **R1 holds** (0.67 %, limit 2 %) and **R2 holds** (0.14 %, limit 0.5 %). The rule is the cause.
- What spoils C5 is that the nine points favour one corner, not that they are few. With 12 points that treat the corners alike the order of the nodes does not count any more.
- The mean pressure is within 1e-5 with every rule.

**Other meshes,** tried after that and in no registered check: worst node in percent, for the order as written and one drawn at random; "many" with 144 points. Cells along the axis and round the quarter, shaft on ring:

| Mesh | today | alike | many |
|---|---|---|---|
| 1 on 2, 32 on 32 | 16.7, 18.3 | 1.5, 1.6 | 0.6, 0.8 |
| 2 on 3, 32 on 32 | 3.7, 5.5 | 2.3, 2.3 | 0.8, 0.7 |
| 3 on 2, 32 on 32 | 12.2, 12.3 | 2.1, 2.1 | 1.0, 0.7 |
| 3 on 1, 32 on 32 | 3.0, 4.1 | 2.2, 2.2 | 0.9, 0.9 |
| 2 on 1, 32 on 28 | 3.5, 7.4 | 2.6, 2.6 | 1.6, 1.7 |
| 2 on 1, 28 on 32 | 4.5, 13.1 | 3.4, 3.4 | 1.2, 1.2 |
| 1 on 1, 40 on 32 | 3.7, 7.4 | 2.4, 2.4 | 0.9, 0.9 |
| 2 on 2, 32 on 27 | 7.5, 8.8 | 3.9, 3.9 | 1.5, 1.5 |

So 12 points are good to about 4 % on all of these, where the nine of today miss by up to 18 %. The 144 points bring it to 1.7 % at 4 to 7 times the time.

## Amendment 1 (2026-12-31, after the trial, before any code that is committed): the way

By the decision rule the way is "alike".

- **W1.** A setting `symmetric_points` of `[contact_solver]`, `false` by default: a contact on triangular second-order faces is summed at the 12 points. In the library `ContactOptions::symmetric_points(true)`. Weighted gaps, areas, gaps by the place, friction and the pressure of the report all follow, since they take the points of the pair.
- **W2.** It changes nothing on faces of hexahedra, whose nine points treat the corners alike already, nor on first-order faces, which have no points.
- **W3.** A point keeps its weight, which was looked up again in the load rule before.

The rows on C5, C6 and the other meshes were seen in the trial, so they are guards and not predictions.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q0 | without the setting: the contact tests of `rcfd-fem`, the case file tests with contacts and `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | the rule: every monomial up to degree 6; the set of points and weights after the corners are exchanged | `<= 1e-15` | the integrals `i! j! / (i + j + 2)!` | 1e-17 | 100 | code verification |
| Q2 | C5 with the setting, in the order as written and in two drawn at random: every nodal pressure | `<= 2.5 %` | half the limit of ADR 1732 | 0.65 %, seen | 4 | solution verification |
| Q3 | the largest difference of a nodal pressure of Q2 between two orders | `<= 1e-6` | the order of the nodes is no input | 1e-11, seen | 1e5 | code verification |
| Q4 | C6, faces that match, with the setting: every nodal pressure | `<= 1 %` | "gets no worse" | 0.60 %, seen | 1.7 | solution verification |
| Q5 | 1 on 2, 3 on 2, and 28 on 32 round the quarter, with the setting: every nodal pressure | `<= 5 %` | limit of ADR 1732 | 1.6, 2.1, 3.4 %, seen | 1.5 | solution verification |
| Q6 | C1 and C4 of ADR 1732 with the setting, Tet10: mean pressure | `<= 1 %`, `<= 2 %` | limits there | 0.2, 0.3 % | 5 | solution verification |
| Q7 | the joint F1 of ADR 1724 with friction, with against without the setting: normal force and force of the bolt | `<= 1 %` | the same body and loads, another sum over the contact | 0.1 % | 10 | code verification |
| Q8 | a press fit of Hex20 with against without the setting | equal bits | W2 | equal | exact | code verification |
| Q9 | the setting with `condense` and without, on Q2: every nodal pressure | `<= 1e-6` | S2 of ADR 1724, a pressure loses a decade or two | 1e-9 | 1e3 | code verification |
| Q10 | time of C5 and of J5 of ADR 1724, with over without the setting | `<= 1.25` | 12 points on 9, and the bodies take their share | 1.05 | 1.2 | code verification |

Q10 by hand on the machine of the project, 4 threads, in turn, three rounds, the smallest of each.

**Planted fault,** committed: the setting is read and today's points are taken. Q2 must fail. By hand: the weights of the two sets of three are exchanged; Q1 must fail.

**Decision rule.** Done if Q0 to Q10 hold and both faults are caught. If Q1, Q3, Q6 or Q8 misses, nothing is delivered. Any other miss: partial, with the numbers. C5 without the setting stays the known miss of ADR 1732, since the default does not change; whether it should is asked of the maintainer.

**Runs.** Linux and Windows, one job each.

## Addendum 2 (2026-12-31): results

Linux: [run 52905266260](https://github.com/c4ss/rcfd/actions/runs/52905266260); every step is green but that of `rcfd-fem`, red with six tests whose hashes were recorded on Windows and which stand on the list of tests skipped on Linux (docs/investigations/f1311-linux-gate/skip-list.tsv). Windows: [run 52906142585](https://github.com/c4ss/rcfd/actions/runs/52906142585), green in every step, those six among them. No existing test is edited.

| Id | Measured | Limit | Met |
|---|---|---|---|
| Q0 | pass, the recorded hashes included | pass | yes |
| Q1 | monomials and exchanged corners: at most 1.1e-16 | 1e-15 | yes |
| Q2 | C5 in three orders: 0.65 % each | 2.5 % | yes |
| Q3 | at most 1.1e-11 | 1e-6 | yes |
| Q4 | 0.60 %, as without the setting | 1 % | yes |
| Q5 | 1 on 2: 1.5 %; 3 on 2: 2.1 %; 28 on 32: 3.4 % | 5 % | yes |
| Q6 | C1 0.17 %, C4 0.30 % | 1 %, 2 % | yes |
| Q7 | normal force 1.6e-5, bolt 1.6e-5 | 1 % | yes |
| Q8 | equal | equal bits | yes |
| Q9 | at most 1.2e-11 | 1e-6 | yes |
| Q10 | seconds without and with: C5 4.67 and 4.04, condensed 1.51 and 1.74 (1.15); J5 57.3 and 46.6, condensed 4.66 and 5.43 (1.17) | 1.25 | yes |
| Faults | committed, today's points taken: Q2 misses with 8.2 %, and Q3; the weights exchanged: Q1 fails | caught | yes |

The seconds are those of whole runs. Other programs were at work: the three runs of one case lie up to 1.6 times apart, so a ratio under 1 is not a gain.

**By the decision rule F-1667 is done.**

**What stays.** Without the setting C5 is as far off as before. With it, faces that do not match still leave up to about 4 % at single nodes on the meshes tried; 144 points would leave 1.7 %.

**For the maintainer: should `symmetric_points` be on by default?** It would change the results of every contact between faces of 10-node tetrahedra a little, and need recorded values again. The agent recommends it, as a change of its own: the default is up to 18 % off at single nodes by the order of the nodes in a file, which no user can see.

## Amendment 2 (2026-12-31, after the results): with friction a solve may not converge

Two pressed cylinders with friction (the case of `u1_the_coupled_tangent_on_the_cylinders`, F-1615) solve with the nine points of the load rule in 45 to 57 iterations a load step. With `symmetric_points` the second load step ends without an answer after 200 iterations, at contact tolerances from 1e-9 to 1e-12 m, by hand on Windows. The bolted joint with friction solves with either rule in about as many iterations. The checks above had friction on that joint only (Q7), so they did not see it. The cause is not known yet; F-1678 (ADR 1762) looks for it. Until then such a case leaves the key out.

Addendum 2 says that `symmetric_points` as the default would "need recorded values again". That was not measured. Tried since with the default switched ([Windows](https://github.com/c4ss/rcfd/actions/runs/52932644361), [Linux](https://github.com/c4ss/rcfd/actions/runs/52942001396)): no recorded value of a result fails, but five tests do, that of the cylinders among them. The recommendation to make it the default is withdrawn until the cause is found.
