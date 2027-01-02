# ADR 1879: F-1823 registration: a hold by the mean of a set, and what each fixed set bears

Status: **REGISTERED 2027-01-01, before any code.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1823-mean-holds.md` ([the brief](briefs/f1823-mean-holds.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the head of the branch `solid-stack`, 210adaea8.

Size (agent): estimate; 2; 0; 0; 600000

## The problem

From the complaint of a user. A round ring is pressed into a round seat with friction and goes through several load states in a cycle. Nothing holds it exactly against a turn about its own axis, so one of its nodes was fixed in space. The warm body around it grows and moves, the ring may not follow at that node, and the node drags it round against the friction. That loads the whole fit, and the largest change from pass to pass sits beside the node. Nothing in the report said how much the node bore.

**What there is today.** `[linear_constraints]` is an equation at each node of a set, so it holds the shape of the set too. `[rigid_sets]` makes the set rigid and `[supports]` are springs to ground; the contact solve refuses both. The reactions of each `[constraints.<name>]` are in the report, summed over its set, but for the end of a static run alone: not for the earlier stages, and not for the states of `[fatigue.states]`.

## Part 1: what each fixed set bears

- **D1.** Each entry of `contact_steps` gets `reactions`: per constraint the sum over its set at the end of that load step, N. Each entry of `states` gets `reactions` of the same form, also without contacts.
- **D2, the warning.** A constraint whose set has at most 8 nodes, on a body with friction contacts: the report warns when its force is more than 1 % of what the friction of these contacts can bear in the same load step, the sum of the coefficient times the normal force. It names the constraint, the force, the share and the step or state where it is largest, and says that such a set drags the body when it grows or moves. The limit of 8 nodes is the count of one face of a quadratic brick.

## Part 2: a hold by the mean

- **D3, the keys.** `[holds.<name>]`: `surface` (weighted by area) or `element_set` (by volume); `direction` (3 numbers: the mean displacement along it) or `axis` (3 numbers: the mean rotation about that direction). With `to_surface` or `to_element_set` the mean of the first set equals that of the second; without, it is zero in space. A node set has no measure of its own and is refused, with advice to name the surface or the body.
- **D4, the displacement.** `d . (sum_i w_i u_i) / (sum_i w_i)` with `w_i` the integral of the shape function of node i.
- **D5, the rotation.** With `r = x - c`, `c` the centroid of the set by the same weights, and `I = integral (|r|^2 1 - r r^T)`, the rotation is `omega = I^-1 integral r x u`, and the hold takes `n . omega`. No point of the axis is needed. A shift gives 0 since the integral of `r` is 0. Growth about ANY point gives 0, since it is a shift plus `a r`, and `r x r = 0`. A rigid rotation gives its own angle, and one about a direction across `n` gives 0. What is not covered: a growth that differs by direction gives a rotation on a set whose `I` differs by direction too; on a round set it gives none.
- **D6, what it bears.** The multiplier of D4 is a force along `d`. That of D5 is a moment about `n`, spread as `w_i (I^-1 n) x r_i`, which has no resultant force. A relative hold puts the opposite on the second set.
- **D7, the solve.** An equation over a whole set is never put in by eliminating an unknown, as ties are: that would join every node of the set with every other. The system is `A x + a l = r`, `a . x = 0`, with `A` the tangent of the iteration. Factored is `B = A + s g g^T`, where `g` is the part of the row at one node, and `s` is taken from the stiffness of the body there. From `x = B^-1 r - l B^-1 a + s m B^-1 g` with `m = g . x`, a small system in `l` and `m` of all holds follows, two unknowns per hold. It uses solves with `B` itself and the rows `a` and `g`, no transposed solve, so `A` need not be symmetric. The `2 h` extra solves are kept as long as the factor is, and made anew with it.
- **D8, condensed bodies.** The eliminated unknowns take part: `B^-1` of the condensed form is a full solve, forward through the bodies, dense at the contact nodes, and back. The extra right-hand sides go the same way, so a mean over a whole body needs no special place. The helper spring is put at a node that the contact keeps, so that it is an entry of the dense part. If a hold's set has no such node, the bodies are not condensed and the report says so.
- **D9.** The start satisfies the rows, and so does each iterate. The residual counts the force of the hold, and the saved state carries `l`.
- **D10, the report.** `holds.<name>` at each load step and state: `force` or `moment`, and `share`: for a force over the sum of the sizes of the nodal forces of loads and contacts on the body, for a moment over the sum of these sizes times the distance from the axis through the centroid. Above 1e-3 the report warns that the hold bears load, so it is a support and not a hold.
- **D11, loose bodies.** The check at the start counts a hold as holding its motion.
- **D12, refused by name:** every analysis but a static one and the states of `[fatigue.states]`, `cg`, `[cut_out]`, `[nonlinear]`, shells and beams in the set. Small rotations only: the row is linear in the displacement.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 a block with friction on a held floor, pressed in stage 1 and pushed in stage 2: `reactions` of the floor in each stage against the loads | 1e-6 of the load | statics | 1e-9 | 1000 | code verification |
| R2 the same, pushed with twice what friction bears, one node of the block fixed along the push: node and floor together against the load; the warning names the constraint, and its share is above 0.5 | 1e-6; said | statics | 1e-9; 1 | 1000 | code verification (message) |
| R3 R2 without the push: no warning | said | symmetry | met | exact | code verification (negative control) |
| R4 two states of `[fatigue.states]`, with and without contacts: `reactions` of each against its loads | 1e-6 | statics | 1e-9 | 1000 | code verification |
| A free ring, six holds, one pressure on all its faces: stress against `-p 1`; each hold over pressure times area, and times the radius for a moment | 1e-8 | exact | 1e-11 | 1000 | code verification |
| B a moment M on a free ring, and a force F: the hold against `-M` and `-F` | 1e-8 | statics | 1e-11 | 1000 | code verification |
| C the helper spring: two nodes, two stiffnesses 100 times apart, for A, B and F: displacements, of the largest | 1e-9 | D7 | 1e-11 | 100 | code verification (independence) |
| D `condense` on against off, for E and F: displacements, contact forces, hold | 1e-7 | ADR 1724 | 1e-9 | 100 | code verification (consistency) |
| E the row alone, on a set with uneven cells, off the origin: a rotation about `n`; about a direction across; a shift; growth about a far point | 1e-12 of the displacement over the radius | D5 | 1e-15 | 1000 | code verification |
| F a ring in a seat off the origin, the seat held elsewhere, both heated evenly by the same and the seat shifted, friction: moment of the relative hold over friction limit times radius | 1e-6 | D5 | 1e-9 | 1000 | code verification |
| G the same, both warming unevenly, one node of the ring fixed against the relative hold: the moment of the node over friction limit times radius, and that of the hold | the hold at most 1 % of the node's | D5 | 1e-3 | 10 | solution verification (comparison) |
| H G in a cycle of states: where the largest change sits with the node and with the hold, and the passes each needs | told | measured | none | none | solution verification (measurement) |
| K every refusal by its key; L without `[holds]` every number as before, every existing test unedited | all; 0 failed | rule 3 | exact | exact | unchanged default output (and messages) |

Planted faults: the reactions of the last load step in every step (R1 fails); equal weights at all nodes (E fails); the helper spring left in (C fails).

## Amendment 1 (2027-01-01, before any run of a check)

- D1: in a cycle each entry of `states` also has `reactions_pass`, the pass that its forces belong to, and the warning names it. It is the last pass, also where the cycle did not repeat and its last pass is reported.
- The header got its brief and size, and the column Kind its four words, before the first push. Checks, limits and sources are as registered.
- D2: without friction there is nothing to compare with. Then the forces are in the report and no warning comes.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R5 R2 without friction: the node against the push; no warning | 1e-6 of the pressure load; said | statics | 1e-9 | 1000 | code verification (message) |
| R6 R2 as a cycle of two states: node and floor against the loads of each; the pass in each state and in the warning | 1e-6; said | statics | 1e-9 | 1000 | code verification (message) |

## Amendment 2 (2027-01-01, while part 2 was written, before any run of a check)

- D5, D6: the integrals are those of the shape functions with the place, `R_i = integral N_i r`, not `w_i r_i`. Then the rotation of a rigid turn is exact on any mesh. The entry of node i is `(I^-1 n) x R_i`, and the moment is spread like that.
- D7: the helper spring does not act along the part of the row at its node, which is almost nothing at the corner of a quadratic tetrahedron, but along the motion that the hold takes away: `d`, or `n x r` at the node. A relative hold has the spring between a node of each set. Its node is the nearest one to the centroid for a displacement, and one far from the axis for a rotation, among those that no constraint or tie has.
- D8: the nodes of the helper springs are kept in the condensation beside those of the contacts. So every set will do, and there is no case without such a node.
- D9: no multiplier is kept from one iteration to the next, nor saved. The residual of a solve is what is left of it after the best multipliers are taken out, and at the end these are what the holds bear. A search along the correction needs the multiplier only while the rows are not met yet: when a prescribed value or a tie with an interference moves nodes of the set. A solve ends only when the rows are met to 1e-10 of their terms.
- D9: the reactions of a step hold, at the unknowns that have no constraint of their own, what the holds bear there. So a saved state has no new form, and the sum of all reactions balances the loads.
- D10: the share of a hold leaves out the thermal loads, which are no force from outside, and the reactions of other constraints. The loads are those of the case, not of each stage.
- D12: metal that yields goes with a hold, since its solve is the same one. The total Lagrangian body does not.
- A case without contacts that has a hold is solved by the contact solve too.
- A planted fault in the place of "the helper spring left in": the term of the spring left out of the small system. Check C.

## Order

Part 1 first, as a request of its own if it is ready earlier. Then part 2. Cut-outs may follow later.

## Addition to amendment 1 (2027-01-01, before any run of a check)

The cases of R1 to R6 were tried by hand as case files with a program without this item, which reads every key they use. No limit changes.

- R4 with friction needs `state_path`, and has `"separate"`. Both strengths of the metal stand in `[fatigue]`, not in the material.
- R5: without friction nothing holds the block across the push or against turning, and the program refuses it. One side of the block is now guided (`constraints.guide`, across the push only). Along the push the node is still the only hold.
- What that program reports at the end of each run: R2, the node with 400 445 N and the floor with 399 555 N of 800 000 N; R5, the node with 800 000.6 N, and 0.6 N at the floor, 1.6e-7 of the pressure load. The estimate of 1e-9 for R5 was too low, and the margin is about 6. R6 repeats in pass 13.

## Results of part 1, and amendment 1a to the case of R3 (2027-01-02)

Hosted run 53212140648 (Windows, commit 99f7e71bf): R1, R2, R4, R5 and R6 pass, **R3 failed**. The report warned that the node bears 69 359 N in load step 2, 17.3 % of what friction can bear.

The warning is true, and the case of R3 was wrong. Its source is symmetry, but its node, taken over from R2, sits on the side x = 0 of the block. The pressed block widens towards both sides, the node stops that on one side, and so it drags the block over the floor. R3 now holds the node in the middle of the block, on the plane of symmetry x = 1. Tried by hand before the next run, with a program without this item: that node bears 4e-11 N of 4e6 N of pressure, and the node at the side the same 69 359 N as in the hosted run.

The limit of R3 is as registered, and no code changed. R3 also asks now that the node bears less than 1e-6 of the pressure load. That checks the symmetry itself.

## Amendment 1b to D2 (2027-01-02, before the next hosted run): the directions of the constraint itself

A trial of the joined program showed a wrong number. One node was held along x, and it lay on a face that another constraint holds along z. The warning gave it 5.18 MN and 117.8 % of what friction can bear, in a state without a load, where statics allow at most 100 %. The sum over the set has every direction, so 5.00 MN of the other constraint were in it. Its own force was 1.36 MN, 31.0 %.

- **D2** now counts the directions that the constraint holds itself. Where two constraints hold the same node in the same direction, the force cannot be split and counts for both.
- **D1** stays: `reactions` have every direction, as the entry at the end of a run always had. The docs say so now.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R7 the block of R3, its node on the side y = 0 in the plane of symmetry, and another constraint that holds this side along y: no warning; the node along x; its force along y above 2 % of the friction limit, so that the case tells the two apart | said; 1e-6 of the pressure load; met | symmetry | met; 1e-9; 6.2 % | 1000 | code verification (negative control) |

By hand with the program of the trial the case of R7 warns with 24 842 N and 6.2 %, as this fault would have it. Planted fault: every direction counted (R7 fails).

## Results of part 2, 2027-01-02

Hosted run 53244278065 (Windows, commit cff14042d): clippy clean, 16 of 17 tests pass: A to F, K, B from a case file, H and R1 to R6 with the repaired case of R3. **G missed its limit.**

| Row | Found | Limit |
| --- | --- | --- |
| G the moment of the hold over that of the node | 1.00e-1 (12.07 against 120.3 N m) | 1e-2 |

The node bears 0.826 of what friction can bear, the hold 0.090. The report warned of the hold, as D10 wants.

My reading is that the program does what the design says, and that the estimate of 1e-3 was wrong. F shows that an even growth and a shift load the hold by less than 1e-6, and C that the helper spring leaves nothing. In G both bodies warm unevenly, so each one turns a little in the mean over its whole volume, far from the fit too. The hold makes these two means equal, which is not the turn that the fit would choose. This was not measured on its own.

The limit stays. G is now an ignored test with the value, beside a told row.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G2 the case of G with the hold between the two surfaces of the fit in the place of the two bodies: its moment over that of the node | told | measured | none | none | solution verification (measurement) |

### G2 and H by hand, with the program of commit e5a0d7efd

| Hold | G: moment, N m | of what friction can bear | H: passes until the cycle repeats |
| --- | --- | --- | --- |
| one node | 120.3 | 82.6 % | 14 |
| the two bodies | 12.07 | 9.0 % | 7 |
| the two surfaces of the fit | 12.32 | 9.2 % | 7 |

- **G2 refutes the reading above.** The mean over the surfaces of the fit bears as much as that over the bodies, so the far parts of the bodies are not the cause.
- **Two causes, as far as the trials show.** The case has no plane of symmetry: the ring is warmer at the top and the seat at one side, so the ring wants to turn and a hold has to bear something. With the ring warmer at the same side as the seat, the case is symmetric and every hold should bear nothing. It still bore 4.0 N m, 2.9 % of what friction can bear. With the ring turned by half a cell it was -4.3 N m, by a third -3.9, and the number of load steps hardly changed it. Without friction it was 4.5e-3 N m, and with a coefficient of 0.01 it was 0.07. So part of it comes from the friction of a round contact, whose answer is not symmetric although the case is. That is the subject of F-1820 and is not followed here.
- No third form of the hold is tried. The docs give the shares and say when the program warns.

## Amendment 3, 2027-01-02: the node of the helper spring

Found with a case of the joined program, before any run of the new row. D7 takes a node that no constraint or tie has. A body that is guided across the hold at every node has none, such as a bar one cell wide, nor has a second body that is held entirely. Both were refused, although the hold has a sense there.

- **D7** takes such a node where there is one, so nothing changes for the cases that ran. Else it takes one that is free along the spring. A body that has neither gets no end of the spring. Only if both have none is the hold refused, as before.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| M a bar one cell wide, guided on both sides and below, pushed along its length, and held along it to a body that is held entirely: the force of the hold against the push | 1e-8 | statics | 1e-11 | 1000 | code verification |

The program before this amendment refuses the case of M.

## Amendment 4, 2027-01-02: the case of G and H was wrong

**All numbers of G, G2 and H above are withdrawn**, those of the hosted run and those by hand, with the two readings drawn from them and the symmetric trials. The test wrote its temperature table with the node numbers of its mesh file. The program numbers the nodes anew when it reads a mesh, and the table has to use its numbers, as the docs say ("from 0 as in the `.vtu`"). So nodes had the temperature of other nodes, up to 147 K off, which the array `temperature` in the `.vtu` shows. The rows A to F, K, M and R1 to R7 have no such table and stand.

The test now takes the nodes from the mesh as it is read, and gives each its temperature by its place. No limit is changed, and G is a live test again until a hosted run has judged it.

By hand with the corrected table, before the hosted run:

| Hold | G: moment, N m | of what friction can bear | H: passes until the cycle repeats |
| --- | --- | --- | --- |
| one node | 94.6 | 76 % | 9 |
| the two bodies | 6.12 | 5.3 % | 3 |
| the two surfaces of the fit | 6.13 | 5.3 % | 3 |

- The hold over the node is 6.5e-2, so **G is expected to miss its limit of 1e-2 again.** G2 still tells that the choice of the two sets does not matter.
- The reason is now a plain one. The ring is warmer at the top and the seat at one side, so the ring wants to turn, and a hold of its turn bears that. With the ring warmer at the same side as the seat the case is its own mirror image, and the hold bore 2.1e-3 N m, 1.8e-5 of what friction can bear. The estimate of 1e-3 for G took no notice of this.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G3 the case of G with the ring warmer at the side of +x, as the seat is: the moment of the hold over friction times normal force times radius | 1e-3 | symmetry | 1.8e-5, seen by hand before this row | 50 | code verification |

The docs say which numbers a temperature table uses, and the shares of this case are those of the table above.

**Why G misses.** Its limit of 1 % was set for a case in which nothing wants to turn the ring. The case of G is not such a one, as its two bodies are warmer at different sides. The limit stays as it is, and G3 is the case that it was meant for.

**The pressures at the fit in H, by hand.** At the largest value over the ring's surface the node gave 33.1 MPa in the warm state and the hold 20.8 MPa; in the cold state 16.9 and 16.0 MPa. The difference of 59 % in the warm state is no property of the method. One node that holds a ring which wants to turn makes a local peak, and its height depends on the mesh. No finer mesh was tried, and there is no exact answer for this case.

**What loads the node, by hand.** The lead saw that the seat stands on a foot at one side, and that the node is fixed in space. Two changes of the case of G tell the causes apart: even warming by 100 K, and the foot replaced by six holds of the mean of the seat's inner surface, so that its centre stays.

| Warming | Seat | Force on the node, N | Moment of the relative hold in the place of the node, N m |
| --- | --- | --- | --- |
| uneven (G) | on its foot | 4731 | 6.12 |
| even | on its foot | 6087 | 1.8e-3 |
| uneven | its centre stays | 1273 | 0.59 |
| even | its centre stays | 0.010 | not run |

- **The node is loaded mostly by drag.** The seat grows away from its foot and takes the ring along, and the node does not move. This alone gives 6087 N. The uneven warming alone gives 1273 N. The two do not add up, because of the friction.
- **The hold does not feel the drag.** With even warming it bears 1.5e-5 of the moment of the node. What it bears in G comes from the uneven warming, so the reason given above for the miss of G stands.
- With the hold over the whole bodies the foot has 4.27 N across the loads, and `total` is zero. That is the part of the hold at the nodes of the foot: its moment times the share of these nodes in the mean, taken from the mesh alone, gives the same number to six digits in G and in both states of H. The docs say so.
