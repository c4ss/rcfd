# ADR 1836: F-1780 registration: the passes of friction end early, but for the last one

- Status: registered 2027-01-01, before code
- Item: F-1780, from the measurement of F-1771 (ADR 1827)
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1780-loose-passes`, on `f1771-estimate-of-yielding`, whose count of factorisations it uses

Size (agent): medium

Brief: [docs/adr/briefs/f1780-loose-passes.md](briefs/f1780-loose-passes.md)

## What was measured

With friction the limit of each point is held while the equations are solved. Then it is moved to the new normal force, and they are solved again: a pass. A load step ends when the limits fit the forces to 1e-10. Each pass is solved to 1e-10 or to rounding, mostly 1e-13, with a new factor in every iteration, since the matrix changes with the points that slide.

In the ring of ADR 1827 (3 700 unknowns, friction 0.1, 15 load steps) a load step takes 15 to 17 passes of 3 to 4 iterations, although the updates are already mixed (ADR 1698, amendment 4). The logs of these runs were read again. Had every pass but the last of its step ended at a share of its first residual, with no contact point changed:

| Share | Nothing yields | 5 % yields |
| --- | --- | --- |
| today | 783 | 797 |
| 0.3 | 327 | 325 |
| 0.1 | 336 | 334 |
| 0.01 | 389 | 401 |

That assumes that the number of passes stays as it is, which nobody has measured.

## Design

- **D1.** `[contact_solver] friction_passes = "loose"`; the default is `"tight"`, as today. In the library `ContactOptions::loose_passes(Some(share))`; the case file takes 0.1. The key is refused where no contact has friction.
- **D2.** A pass ends after at least one iteration when its residual is at most the share of its first one and no contact point has opened, closed or changed its face in the last iteration.
- **D3.** A loose pass never ends a load step. When its state would be accepted, the same pass goes on from there as tightly as today, without an update. The test of acceptance is then made again. All later passes of the step are tight.
- **D4, back to tight.** A tight pass mostly begins with a smaller residual than all before it. When more than 5 passes of a load step did not, the rest of the step is tight, and the log says so. When a loose step fails or runs out of passes, it starts again with tight passes, before the second tries of today.
- **D5.** Nothing is stored for it, so a state kept by an older program still fits. Whether a step is tight follows from the passes that it has made.

## Rows

A block pressed on a wider plate and pushed along it, as in ADR 1755, 8-node cells, 5 by 5 by 3 on 7 by 7 by 3, 5 load steps to press and 5 to push. F1: friction 1.0, nothing slides. F2: friction 0.15, a part slides. F3: friction 0.15 and the top moved by 0.1 mm, all points slide. F4: as F2 with a load and a strength at which a part of the metal yields.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| G1 | F1 to F4, loose against tight: displacements, normal and friction forces, slip, largest von Mises stress, each over its largest value | 1e-6 | the lead | 1e-8 | 100 | code verification |
| G2 | factorisations of F1 to F4 together, tight over loose | at least 1.5 | the lead: below that the setting is not kept | 2.0 (2.3 in the ring) | 1.3 | code verification (performance) |
| G3 | the same for each case alone | at least 1.0 | the setting may not harm | 1.3 to 2.3 | 1.3 | code verification (performance) |
| G4 | a share of 0.99, which ends every pass after about one iteration, on F2 and F3 | ends, G1 holds, and the log says at least once that the step went back to tight passes | the lead | met | exact | code verification (robustness) |
| G5 | the setting not given: every older test of contact, friction and yielding, unedited | 0 failed | default output | 0 | exact | unchanged default output |
| G6 | a case file with the key and no friction | refused at the key | D1 | met | exact | code verification |
| G7 | the ring of ADR 1827 with friction, on this machine: factorisations and passes, tight over loose | told, no limit | prediction of the lead 2.3 | 2.0 | none | code verification (performance) |

The passes are printed beside the factorisations in every row.

**What can go wrong in G1.** Today's acceptance lets a friction force change by what a slip of 1e-6 of a face stands for, which is coarse. What makes the forces exact in practice is the 1e-10 on the limits. Two ways to the same answer could therefore differ by more than 1e-6 in a friction force. The limit is not moved for that.

**Planted faults.** (1) A loose pass may end a load step: G1 must fail. (2) The way back of D4 is left out: G4 must fail.

**Decision rule.** Kept, off by default, if G1 to G6 hold. If G2 is missed, the code is not merged and the record goes to main. If only G4 is missed in its last part, a case that goes back has to be found, by an amendment before it is run.

## Amendment 1 (2027-01-01, before any run of the code): the coupled tangent was counted and is left

With `coupled_friction` the limits follow the pressure inside the solve, so that there is almost no outer repetition. Counted in the same ring, 15 load steps, 2 threads:

| | Factorisations | Passes in a load step |
| --- | --- | --- |
| nothing yields, today | 783 | 16.7 |
| nothing yields, coupled | 315 | 2.1 |
| 5 % yields, today | 797 | 14.9 |
| 5 % yields, coupled | 457 | 2.4 |

The prediction for loose passes is 336 and 334. The coupled matrix is not symmetric, so a factor of it takes about twice the work and the memory of a symmetric one, and rcfd has only the envelope factor for it. It is not clearly better in count and worse in cost. Left, as the lead decided beforehand for this outcome.

## Amendment 2 (2027-01-01): G7, the ring of ADR 1827, on this machine

Windows, one thread for each run, two runs beside each other, so the times are rough and the counts are not.

| 15 load steps | Factorisations, tight and loose | Ratio | Passes, tight and loose | Time, s |
| --- | --- | --- | --- | --- |
| nothing yields | 782, 438 | 1.79 | 250, 263 | 104, 60 |
| 5 % yields | 797, 448 | 1.78 | 224, 229 | tight stopped at its time limit of 115, 76 |

The passes are counted by their updates; the tight solve that ends each step, about 15 more, is not in the loose numbers.

Every number of the report that was compared (normal force, share of friction, sliding share, largest slip, dissipated work, and for the yielding run the largest pressure and plastic strain) agrees to 1.3e-9 or better. **The prediction of 2.3 was too high:** it took the logs of tight runs as they were. The loose ones need a few passes more, and the tight solves at the end of each step come on top. 1.79 is above the limit of 1.5, which G2 judges on other cases.

## Amendment 3 (2027-01-01): the hosted rows; the code is not merged

Hosted run 53144136167, Linux. Factorisations, and in brackets passes:

| Case | Tight | Loose, 0.1 | Ratio | Loose, 0.99 |
| --- | --- | --- | --- | --- |
| F1, nothing slides | 105 (53) | 62 (62) | 1.69 | not run |
| F2, a part slides | 237 (71) | 178 (81) | 1.33 | 236 (80) |
| F3, all points slide | 220 (63) | 195 (75) | 1.13 | 214 (75) |
| F4, metal yields | 238 (71) | 175 (80) | 1.36 | not run |
| together | 800 | 610 | 1.31 | |

| Row | Result | |
| --- | --- | --- |
| G1, F2 to F4 | every quantity of every step within 1e-6 | met |
| **G1, F1** | displacements, forces and stress within 1e-13; **the slip apart by 3e-4 to 2e-2 of its largest value** | **missed** |
| **G2** | **1.31, limit 1.5** | **missed** |
| G3 | 1.13 to 1.69 | met |
| G4 | ends, G1 holds, but **no step went back to tight passes** | **missed in its last part** |
| G6 | refused at the key; without the key and with `"tight"` the same 149 factorisations, loose 121 | met |
| G7 | amendment 2: 1.79 and 1.78 | told |
| both planted faults | their tests were red without them | say nothing |

- **By the decision rule the code is not merged.** It stays on the branch `f1780-loose-passes`, and this record goes to main.
- **Why less than in the ring.** A case where more points slide gains less: 1.69, 1.33, 1.13. In the ring 1.79 was measured before these rows, on a case that they do not contain. That is no reason to read G2 differently. Whether the ring is the better case to judge by would need a new registration, with a ring that has not been run.
- **The slip of F1.** Nothing slides there, so the slip is what is left of it beside displacements that agree to 2e-15. That it is only rounding is likely and was not checked; its size was not printed.
- **Parked,** as the lead decided on this record. The 1.79 of the ring was known before the rows ran, so it decides nothing. The lesson of G4: a way back needs a case that is known to take it before the rows are written.
- ADR 1827, named above, is the record of F-1771. It comes to main with that item.
