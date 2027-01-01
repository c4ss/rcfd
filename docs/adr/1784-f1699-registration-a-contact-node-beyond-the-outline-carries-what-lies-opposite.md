# ADR 1784: F-1699 registration: a contact node beyond the outline carries what lies opposite

Status: **REGISTERED 2026-12-31, before any hosted run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1699-contact-outline.md` ([the brief](briefs/f1699-contact-outline.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1736 ([ADR 1792](1792-f1736-registration-a-press-fit-gives-the-right-pressure.md)). Builds on F-1681 ([ADR 1765](1765-f1681-registration-a-contact-solve-that-goes-round-says-where-and-what-to-do.md)) and on the weighted gap of ADR 0551.

Size (agent): done; 0; 0; 0; 91000

## The problem

A node of the first surface that lies beyond the outline of the second bears nothing, though up to half of its area may lie opposite. A rigid block that hangs over an elastic one by part of a cell shows it. Without lateral contraction the pressure is `E d / H` at every place. By hand, before this text, today's contact gave 0.17 to 1.55 times that at single nodes.

## The first way, and why it fails

The plan was to give the node the covered area, and to take its gap at the centre of that part. Two things speak against it.

- **A common rotation of both bodies opens or closes the contact.** The force acts at the node and the opposite one at the centre of the covered part. The gap then changes by the rotation times the distance of the two, though nothing moved against each other.
- **Taking the shape functions at the centre on both sides cures that, but does not carry an even pressure.** The force at a node of the opposite surface is the integral of its shape function, not its value at one place times the area. On triangles the two differ, also away from the outline.

## The way taken

- D1. With `sliding = "small"`, for first surfaces of 3- and 4-node faces against a surface. Each first face is cut with each opposite one, in the plane of the first, in the undeformed model. The pieces get integration points that are exact to the second degree and lie on no edge.
- D2. The gap of node `a` is `int W_a g dA / A_a` over the covered part, with `A_a = int N_a dA`. The force goes to both sides by the same integrals, so an even pressure passes, whatever the cells, and a common motion changes no gap. `W_a` is the combination of the shape functions of a face that is orthogonal to those of its other nodes over the covered part, with `int W_a N_a dA = int N_a dA`; the sum of all `W_a` is 1. This is the dual basis of the mortar methods. The force of a node then goes to the node itself on the first side, and where both sides have the same faces to the one opposite, as today.
- D3. **A node that is covered by less than 0.4 of its area leans on its neighbours:** its pressure is a mean of theirs, by the integrals `int N_a N_b dA`, and its weight goes to them. It has no gap condition of its own. At a corner where all neighbours are slivers it leans on nodes that lean. Where a contact is nothing but slivers, the best covered ones bear.
- D4. The pressure that is told at a node is the mean of the pressure over its covered part, not its force over its area. A node inside takes nothing from the nodes at the edge of the contact into this mean, since a pressure there can have no largest value (ADR 1792).
- D5. Friction uses the same integrals and areas.
- D6. The report has `covered_area` and `nodes_partly_covered`. `area` and `mean_pressure` stay those of the whole first surface. The `.vtu` has `contact_covered`, the share of the area of each node that lies opposite. A node that leans has status 2 while its pressure is above 0. The warning `outlines do not match` falls away for such a contact; a note says how many nodes are covered in part.
- D7. Without `sliding = "small"` nothing changes, and neither does anything for ten-node cells, for a rigid plane, cylinder or sphere. A ten-node first surface still loses what lies beyond the outline. That is not part of this record.
- D8. The key `sliding` is not on main at the time of this text, so this is a part of it and needs no key of its own.
- D9. The triplets of such a contact are added up as they come, since a node takes in all nodes of the faces opposite, and the list would grow with the square of their number.
- D10. The places opposite are looked for once per solve, since they stay.

### What was tried by hand

Two elastic blocks, 5 cells wide, one over the other, with a gap tolerance of 1e-7 m.

- **The shape functions as weights (`W_a = N_a`), each node for itself.** A sliver of 1 % of a node's area held the edge of the lower block at one point. Its force over its area went up to 80 times the mean. With the covered area in the penalty, 8 of 18 cases did not end in 20 augmentations.
- **The same with D3.** All ended in 3, at 1e-8 m as well. But nodes next to small faces could open though their neighbours bore: on two rings with the same irregular faces 0.3 % of the area was open. Each row of the contact also takes in all nodes round it on the first side, and the solve of such rings took 1.3 times as long, 3.3 times with other cells opposite.
- **D2 and D3.** All end in 2 at 1e-8 m, the largest pressure is that of blocks without overhang within 15 %, and with the same faces on both sides nothing opens.

## Checks

New test files `crates/rcfd-fem/tests/sa_contact_covered_f1699.rs` (O) and `crates/rcfd-api/tests/solid_case_contact_outline_f1699.rs` (A). The blocks: 5 by 5 cells of 1 m, 2 m high; the upper one is a cell larger on both sides.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| O1 | rigid over elastic, hexahedra and tetrahedra, overhang 0, 0.01, 0.03, 0.1, 0.25, 0.4, 0.5, 0.6, 0.9 and 1 cell on one side, and with 0.6 on the other: each node with something opposite, and the whole force, against `E d / H` | 1 %; 0.1 % | closed form | 0.03 %; 0.003 % | 0.9 %; 0.1 % | code verification |
| O2 | the same with upper cells of 0.7 and 1.3 times the size, and with nodes moved so that no face is a parallelogram | 1 %; 0.1 % | closed form | 0.06 %; 0.003 % | 0.9 %; 0.1 % | code verification |
| O3 | a small rotation of both bodies: the largest gap that it makes | 1e-12 m | D2 | 5e-18 m | 1e-12 m | code verification |
| O4 | friction 0.2, slid by 0.05 m: the friction against 0.2 times the force; the pressure at each node | 0.1 %; 1 % | closed form | 1e-14; 1e-13 | 0.1 %; 1 % | code verification |
| O5 | the covered area against the one that lies opposite; the whole area; no share above 1; without `sliding = "small"` none | 1e-9; 1e-12; 1e-9; none | geometry | 1e-15; 1e-15; 1e-15; none | as the limit | code verification |
| O6 | two elastic blocks, 13 overhangs, tolerance 1e-8 m: the largest told pressure over that without overhang; the solves of a load step | 1.2; 6 | D3 | 1.14; 2 | 0.06; 4 | solution verification |
| A1 | the rigid block as a solid case: force, largest pressure, `area`, `covered_area`; in the `.vtu` the share, the pressure and the status of each node | 1 %; 1 %; 1e-9; 1e-9; 1e-5; 1 %; no other | closed form, geometry | 0.5 %; 0.5 %; 1e-15; 1e-15; 1e-15; 0.5 %; none | 0.5 %, else as the limit | code verification |
| A2, A3 | the note and no warning of the outlines; with `"finite"` the warning, no mark, no `covered_area` | yes | D6, D7 | yes | none | code verification |
| U | the tests of F-1681 and F-1736, unedited | pass | D2 | pass | none | code verification |
| B | the other tests of contact, unedited | pass | D7 | pass | none | unchanged default output |
| T | by hand: the contact solve of two rings of irregular four-node cells, 24 round the quarter, against the way before, with the same and with other cells opposite | 1.5 times; 2.5 times | the user's time | 1.1; 1.9 | 0.4; 0.6 | solution verification |

A1: the half percent is the penetration that the tolerance of the solver allows by default, not the contact.

T: rings of two layers of cells are the worst case, since nearly all their nodes are near the contact. The time goes into the factor.

Planted faults, each a patch: the whole area in place of the covered one (O1 must fail); no node leans (O6 must fail); a face of four nodes is taken as a parallelogram (O2 or O3 must fail).

## What it does to round surfaces

The two rings of ADR 1792, irregular four-node cells, the drawn distance left out, by hand. The mean stays: 1.025, 1.006, 1.039 and 1.009 of the closed form.

| Largest pressure off the outline, over the closed form | before | now |
| --- | --- | --- |
| 12 cells round the quarter, the same opposite | 1.68 | 1.17 |
| 24 | 1.36 | 1.11 |
| 12 against 10 | 1.96 | 1.37 |
| 24 against 20 | 2.15 | 1.34 |

Friction on irregular facets, slid by 50 µm at 12 cells round the quarter: 5 % too much in place of 25 % with the same cells opposite, 33 % in place of 39 % against 10 cells. F-1744 (ADR 1800) goes on with it.

## Amendment 1, 2026-12-31, before any hosted run was read

The first run was stopped before it started. The lead asked for three additions.

**The share of 0.4 in D3 is a number that was chosen.** By hand, the checks O with other shares:

| Share | O2, pressure at a node | O6, largest pressure | O6, solves |
| --- | --- | --- | --- |
| 0.1 | 0.16 % | 1.18 | 3 |
| 0.2 | 0.20 % | 1.19 | 3 |
| 0.3 | 0.11 % | 1.14 | 3 |
| 0.4 | 0.06 % | 1.14 | 2 |
| 0.5 | 0.06 % | 1.13 | 2 |
| 0.6 | 0.06 % | not known | one case of 13 does not end |

- The force is the same to 0.0001 % with all of them, and O1 stays below 0.04 %. The two rings do not change in any printed digit, since all their nodes are covered.
- At 0.6 one node misses the gap tolerance of 1e-8 m, by 7e-8 m, after 20 augmentations. Without the rule a sliver of a node holds one point fast (see "What was tried by hand"). So any share from 0.1 to 0.5 serves, and 0.4 stays.

**The report** has `nodes_with_the_pressure_of_neighbours`, the number of nodes that lean, and the note says it. A1 also checks this number against the shares in the `.vtu` (limit: equal). It also has `outline_treated`, true or false, for every contact with `sliding = "small"`.

**Ten-node cells.** The warning `outlines do not match` stays there and now says that `sliding = "small"` does not treat the outline of such cells.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A4 | the rigid block of A1 with ten-node cells: `outline_treated` false, no `covered_area`, no mark, the warning with its new sentence | yes | D7 | yes | none | code verification |

A4 prints its force and largest pressure for the record, without a limit. By hand they are 0.82 and 2.82 times the closed form: too little force on too few nodes, as before this record.

**What users of `sliding = "small"` will see.** Their numbers differ from those of versions before this one.

- `contact_pressure` is now the mean over the faces round a node, and no longer the force of the node over its area.
- Single nodes scatter less. On two rings with a fit and irregular cells the largest one off the outline fell by 18 to 38 %. The mean pressure of these rings moved by less than 1 %.
- Where the first surface hangs over the outline, the nodes at the edge now bear and those beside them bear less. A rigid block over an elastic one had 0.17 to 1.55 times the right pressure there, and now has it within 0.1 %.

## Amendment 2, 2026-12-31, after the Linux run and before the run of what it changes

The Linux run 53048834563 at 5037973ab: every test met its limits, and the three planted faults of this record and the three of ADR 1792 were caught. The fault of ADR 1765, which looks for the places in the deformed state, was **not** caught by U2.

The reason is D1. The pieces of the faces are cut in the undeformed model and keep their weights. Where the opposite place is then looked for decides much less, and the answers of U2 stay the same within its limits even with the fault. With `drawn_distance = "ignore"` it still decides, since the distance left out is taken at the undeformed places. So the patch stays and its command names K1 of ADR 1792 in place of U2. Limit: K1 must fail with it. U2 stays as a test.

## Results (2027-01-01)

Hosted runs of the code at 5037973ab: 53048834563 on Linux with the new tests and the planted faults, 53048864922 on Windows with the new tests, the solid cases, the contact tests of the solver and those of the program and of projects (381 tests). 53052108732 on Linux for the one fault of amendment 2. Every test passed on both; no test on main was edited.

| Id | Both systems | Limit |
| --- | --- | --- |
| O1 force; pressure at a node | 0.0025 %; 0.029 % | 0.1 %; 1 % |
| O2 the same | 0.0025 %; 0.064 % | 0.1 %; 1 % |
| O3 | 8.7e-18 m | 1e-12 m |
| O4 friction; pressure | 4e-15; 4e-14 | 0.1 %; 1 % |
| O5 | 1e-15 | 1e-9, 1e-12 |
| O6 largest pressure; solves | 1.143; 2 | 1.2; 6 |
| A1 force, pressure; areas and shares | 0.50 %; 1e-15 | 1 %; 1e-9, 1e-5 |
| A2, A3, A4, U, B | met | |
| T by hand on Windows | 1.05; 1.43 times | 1.5; 2.5 times |
| planted faults | the three of this record, the three of ADR 1792 and, with K1, the one of ADR 1765: caught | |

A4 for the record: 0.82 of the force and 2.82 times the pressure with ten-node cells.

Decision: done for first surfaces of 3- and 4-node faces. Ten-node first surfaces are open, so the item is partial.

Size (actual): three commits of the agent; three hosted runs; not measured.
