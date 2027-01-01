# ADR 1828: F-1772 registration: the bodies of a cut-out named by the user

Status: **REGISTERED 2027-01-01, written before the code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1772-cut-out-bodies-named.md` ([the brief](briefs/f1772-cut-out-bodies-named.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: ee38e45be (`solid-trial-17`), since `[cut_out]` is not on the main branch.

Size (agent): done; 0; 0; 0; 250000

## What is there

`[cut_out]` (F-1659, ADR 1741) finds the body of the finished run for each body of the cut-out by the centres of its cells at the cut faces (D4 there). A centre that lies in a second body refuses the case. Between equal meshes this is right. Where two bodies touch and the piece is meshed finer, the surfaces of the two meshes differ by the height of an arc over its chord, and more at an edge or a corner. Small cells at the contact then have their centre in the other body, although nothing is wrong.

A body is here, as there, all cells that hang together by nodes.

Since F-1687 (ADR 1771) the `.vtu` of a run says by name which body, element set and material a cell has. It does not for a case with one material and without `[bodies]`, nor in older files.

## Decisions

**D1, the setting.**

```toml
[cut_out.bodies.ring]        # any name; the report uses it
element_set = "ring"         # of this mesh, required
finished = "ring"            # of the finished run: a body, an element set or a material

[cut_out.bodies.housing]
element_set = "housing"
finished_at = [0.05, 0.0, 0.01]   # instead: a place inside the body, for a file without names
```

One of `finished` and `finished_at` is required. A name is looked for among the bodies, then the element sets, then the materials. Without `[cut_out.bodies]` nothing changes, neither a bit nor a refusal, but for the added words of D5.

**D2, what an entry means.** It holds for every body of the cut-out that has a cell in `element_set`, and allows the bodies of the finished run that have a cell in `finished`, or the one that holds `finished_at`. With one such body, as in the rule, all nodes of the cut-out's body are looked up there, whatever lies nearer. With several, such as the pins of one set, each body of the cut-out finds its own among them as today. A body without an entry is found as today. Two entries that give one body different partners are refused.

**D3, a node outside its body** takes the cell with the nearest point, and that cell's field is continued from there over the small distance, as today (ADR 1741 D3). The nearest point's value alone would spoil a rotation or an even strain, which this keeps exactly.

**D4, how far.** Two limits, since a distance alone does not show a swapped pair of thin bodies.

- A node of a cut face may lie outside its named body by 0.1 of the longest edge of the cell there. That is the height of an arc over its chord for 8 cells round a circle, about the coarsest mesh in use; the 0.05 of an unnamed body stands for 16. The larger value is safe here because the body is known and the next point can not pull a node into another one. `cut_out.distance` replaces it as today. Beyond it the case is refused with the node, its place, its body and the distance.
- At least half of the cells by which a body is found, those at the cut faces or else all its cells, must have their centre in the named body. If not, the case is refused as a wrong pairing, with the count and a place, also with a large `cut_out.distance`.

Nodes away from the cut are not refused for their distance, since a fillet may be new (ADR 1741, amendment 1). For them the report says how far they lie.

**D5, today's refusal** ends with the way out: "..., or name the body of the finished run it belongs to: cut_out.bodies".

**D6, the report.** `cut_out.bodies.<name>` has `element_set`, `finished` with `found_as` (`body`, `element_set` or `material`) or `finished_at`, the number of nodes on the cut faces, `nodes_outside`, `largest_distance`, `largest_distance_at`, the `limit` there, and `cells` with `cells_outside` of the second limit. With a temperature taken, `temperature` has the same three numbers for all nodes of the body.

**D7, refused by name:** a set that this mesh does not have; a name that the file does not have, with the names it has, or that it has none and `finished_at` is the way; both or none of `finished` and `finished_at`; a place outside every body, or one where two bodies lie over each other.

## Checks

New file `solid_case_cut_out_bodies_f1772.rs` in `rcfd-api`. "The fit" is a quarter of a shaft in a ring, coarse: 4 cells round the quarter. The piece is the lower half with both bodies, cut across the axis, with 1, 2 and 3 times as many cells each way. Touching: both drawn to one radius. Press fit: an interference in the contact and, in a second form, in the drawing. Meshes and files are written by the tests.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A equal cells, both bodies named as the rule would find them: displacement, temperature and the rest of the report against the case without names | equal bits | brief, point 1 | equal | exact | unchanged default output |
| B the piece finer by 2 and by 3 without names: refused, and the text has `cut_out.bodies` | refused | brief, point 4 | refused | exact | code verification |
| C a finished file with a rotation and 400 K in the shaft, rest and 300 K in the ring; touching, drawn with overlap; 1, 2, 3 times: every node of both bodies against the field of its own body, over the largest value | 1e-9 | tolerance table, closed form exact for the discrete problem | 1e-14 | 1e5 | code verification |
| D a solved fit, touching and pressed, with heat: displacement put on the cut, and temperature, of the piece 2 and 3 times finer against the piece with equal cells, at the corners both have, over the largest | 1e-8 | tolerance table, same discrete problem by two routes | 1e-12 | 1e4 | code verification |
| E D after the solve: displacement at those corners inside the piece, over the largest | 2 % | ADR 1741, H1 | 0.5 % | 4 | solution verification |
| F the jump of D between shaft and ring, at the corners of the contact on the cut, against the finished run, over the largest displacement | 1e-8 | as D | 1e-12 | 1e4 | code verification |
| G the two names swapped, at the default distance and at a distance of 1 m | refused | D4 | refused | exact | code verification |
| H a contact with a ridge that the coarse mesh cuts off: `largest_distance` and its place against the geometry; refused when `distance` is set below it | 1e-9 relative | tolerance table, as C | 1e-12 | 1e3 | code verification |
| I names by body, element set, material and place give the same; every refusal of D2 and D7 | as said | D1, D2, D7 | as said | exact | code verification |
| J existing tests of `[cut_out]`, unedited | 0 failed | brief, point 1 | 0 | exact | unchanged default output |

Planted fault, committed as a patch: the nodes of a named body are looked up in all bodies. C must fail.

## Decision rule

**done** when A to J hold in a hosted run and the planted fault is caught; **partial** otherwise. A miss of A, C, G or J: not merged.

## Not covered

- Two bodies of the finished run that share nodes are one body. The displacement has no jump there.
- Whether a contact that is open or slides in the finished run does the same in the piece: that is the contact's own solve.

## For the lead: roadmap entries

> F-1772 is not in the roadmap yet. Title: "`[cut_out]`: the user names the body of the finished run for each body of the piece". Status after this registration: in progress. Depends on F-1659.

## Amendment 1, 2027-01-01: one rule for all entries; before any run

No limit is changed. D2 said that with several allowed bodies each body of the cut-out finds its own "as today", so by a refusal when its centres lie in two. Two pins that touch would meet today's fault again. It now takes the allowed body that holds most of its centres, and the second limit of D4 holds for that one.

## Amendment 2, 2027-01-01: the mesh of the fit, after the first run on a desktop

No limit and no code of the library is changed. The fit had 4 cells round the quarter and 3.3 mm along the radius. On it B was missed for the piece 2 times finer: no centre of its cells lay in the other body, so the case was not refused, rightly. It was refused at 3 times. The fault needs cells that are small beside the height of the arc. The fit now has 3 cells round the quarter and 1.7 mm along the radius, for all checks. A and H also compared what the test itself makes differ: the paths of the written files, and a distance in its last bit.

## Addendum, 2027-01-01: results

Hosted run 53099531735 (Linux, commit 8a88c5a40): 10 test files, 49 passed, 0 failed, 2 ignored that were ignored before. The values are from the same tests run as a program on a desktop (Windows).

| Check | Limit | Value | Verdict |
| --- | --- | --- | --- |
| A equal cells, with and without names | equal bits | equal | pass |
| B 2 and 3 times finer without names | refused, with `cut_out.bodies` | refused, touching and overlapping | pass |
| C own field of each body | 1e-9 | 3.8e-16 displacement, 2.8e-16 temperature | pass |
| D values put on the cut | 1e-8 | 0 | pass |
| E displacement inside | 2 % | 1.24 % touching, 1.18 % pressed, both 3 times finer | pass |
| F the jump at the contact | 1e-8 | 7.0e-16; the smallest step is 4.1e-6 m (pressed 2.1e-5 m) and 21.6 K | pass |
| G names swapped, default and 1 m | refused | refused: at least 132 of 144 cells lie outside | pass |
| H distance of a ridge of 1 mm | 1e-9 relative | 2e-15, at the ridge; refused at 0.5 mm | pass |
| I ways to name, refusals | as said | as said | pass |
| J existing tests, unedited | 0 failed | 0 failed | pass |

E came out at 1.24 % where 0.5 % was estimated, a margin of 1.6 instead of 4. It is the change of the solution with the mesh, and the fit of Amendment 2 is coarse round the arc.

The planted fault is caught: C fails with it, and so do A, D to F and H (on the desktop). Decision: **done**.

The patch `solid_case_preload_f1614.rounding.mutation.patch` does not apply to this branch. It does not apply to its base ee38e45be either.

> F-1772: status done by ADR 1828. `[cut_out.bodies.<name>]` names the body of the finished run for an element set of the piece, by name or by a place inside it.

Size, actual: done; 0; 0; 0; about 480.

## Amendment 3, 2027-01-01: a small fillet with cells of 1/10; written before its code and before any run

The need of the users is a piece whose corner has a small fillet and cells of about 1/10 of the coarse size. The checks above stop at 3 times finer.

**D8, the share of D4 is one of volume.** D4 counts cells. A fine mesh has most of its cells where the two meshes differ, so that a right pair could be refused although next to nothing of the body lies outside. From now on at least half of the **volume** of those cells must belong to cells with their centre in the named body. Of several allowed bodies the one with the largest volume is taken. The report keeps the two counts and adds `volume_outside`, a share from 0 to 1. A swapped pair lies outside with nearly all its volume and is refused as before.

"The corner" is an insert of 40 mm half width with a fillet of 4 mm at its edge, in a part that follows it without a gap. The whole model has one flat face across the fillet, 5.7 mm long; the piece has the fillet with cells of 0.57 mm on it.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K the field of C on the corner, piece with cells of 1/10: every node against the field of its own body; names swapped | 1e-9; refused | as C and G | 1e-15 | 1e6 | code verification |
| K2 the same with so many cells at the fillet that more than half of them, by number, lie outside | accepted, `volume_outside` below 0.05 | D8 | 0.003 | 10 | code verification |
| L press fit at the corner and pressure in the insert, slice with fixed thickness; the piece ends 2, 3 and 4 fillet radii from the fillet: largest von Mises stress of the outer part on the fillet, 3 against 4 radii | 5 % | the advice of the documentation, two or three times the size of the detail | 2 % | 2.5 | solution verification |
| L2 the same at 4 radii against the whole model with the fillet and the cells of the piece | 10 % | the warning level of `stress_difference`, ADR 1741 | 4 % | 2.5 | solution verification |

The piece of L has the very cells of the fine whole model, so that L2 shows the error of the cut alone. The values at 2 radii are written down without a limit. A miss of L or L2 is a statement on where to cut and not on the code: the row then stands as a known miss with its value, and the documentation says it.

Second planted fault: each cell has the volume 1. K2 must fail.

## Amendment 4, 2027-01-01: a contact that the cut goes through; written before its code

A user's run ended with "the gap tolerance … not met after 20 augmentations" where the cut goes through both bodies of a contact. The program as it is today (4bdae621a) does the same with the fit of this record when its cells are linear tetrahedra and finer than those of the whole model, on each of the four meshes tried. With quadratic cells all of them run. So do pieces with the cells of the whole model.

**Why.** With linear cells the gap is taken at each node of the first surface. A node on the cut lies opposite the edge of the other body, which is on the cut too. Both sides have the displacements of the whole model there, so the gap is given. On other cells than those of the whole model it is not zero, and no force can change it. The force in the contact grows with each augmentation and then the run is refused. With quadratic cells the gap of a node is a mean over its faces, which takes in nodes that are free, and it can close.

**D9, what is left out.** In the contact solve, a condition whose gap depends on prescribed unknowns alone is left out from the moment when it misses the tolerance. Not the faces: a face beside the cut also carries the free nodes of its next row, and without it a strip one cell wide would bear no pressure. The condition alone has no such effect. Its force goes to prescribed unknowns only, so the displacements are the same with it and without it, and only the reactions and the pressure told of that node differ.

- "Depends on prescribed unknowns alone": the part of the gradient of the gap at free unknowns is at most 1e-6 of its largest value. Meshes from files in single precision miss a plane by about 1e-7.
- It holds for every prescribed displacement, not only for a cut.
- A condition that meets the tolerance stays. So no run that ends well today changes by a bit: such a gap is the same in every augmentation, and one that misses the tolerance was always refused.
- With several load steps the cut moves in steps, and the full interference is there from the first. A condition left out in one step stays out in the later ones of that solve.

**D10, what is said.** The entry of the contact has `nodes_with_given_gap`, the number of conditions left out, where there are any, and the run says one line with that number. At these nodes the pressure is 0 and the gap is not told.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| N1 the fit with linear tetrahedra, cut through both bodies, three finer meshes, also with three load steps and with small sliding: the run ends, with the number in the report and one line; no more than the nodes of the first surface on the cut | there | D9, D10 | as said | exact | code verification |
| N2 in `rcfd-fem`: the displacement against a solve whose held nodes are open by an initial gap of 1 m, over the largest | 1e-12 | the same free equations | 1e-16 | 1e4 | code verification |
| N3 displacement inside the piece of N1 at the corners shared with the whole model, against the piece with equal cells | 5 % | E has 2 % with quadratic cells; linear ones are stiffer | 2 % | 2.5 | solution verification |
| N4 the piece with equal cells has no such field; existing tests of contact, unedited | none; 0 failed | D9 | 0 | exact | unchanged default output |

Third planted fault: the condition is never left out. N1 must fail.

## Addendum, 2027-01-01: results of amendment 3

Hosted run 53126208127 on ubuntu-24.04, of e389157cd: clippy clean, 7 passed, 0 failed.

| Check | Limit | Found |
| --- | --- | --- |
| K, cells of 1/10 | 1e-9 | displacement 3.9e-16, temperature 2.8e-16; swapped names refused |
| K, 60 cells on the fillet and 30 thin layers | 1e-9 | 6.2e-16, 2.8e-16; swapped names refused |
| K2 | accepted, below 0.05 | 2841 of 3968 cells outside, 0.0032 of their volume |
| L, 3 against 4 radii | 5 % | 3.5 % |
| L2, at 4 radii | 10 % | 8.9 % too low |

Without a limit: at 3 radii the largest stress on the fillet is 12.1 % too low, at 2 radii 16.9 %. L2 is near its limit. Here the whole model has one flat face across the fillet, and the cut keeps part of that error; a finer whole model helps as well as a cut farther away. Both planted faults are caught: the first by C, the second by K.

## Amendment 5, 2027-01-01: the size of a gap left out; before any run of amendment 4

`nodes_with_given_gap` of D10 has `number` and `largest`, the largest gap or overlap among the conditions left out, in m, and the line of the run says both. A cut in a bad place would otherwise pass unseen. N1 also asks that `largest` is above 0 and below the interference, and N2 that the gaps told are the overlap given to the blocks, to 3e-12 m.

## Amendment 6, 2027-01-01: conditions that the cut gives for the greater part; written before its code is committed and before any hosted run

Amendment 4 is not enough for bricks. This was found with local runs of the program on the fit of this record with linear bricks, and the threshold below was chosen from runs with a trial build of the same cases. So the checks confirm the rule on cases that were seen before; the limits were set with their values known to about two digits.

**What was wrong.** With linear bricks the gap is taken at each node of the first surface. That node lies on the cut and is held. The place opposite is a mean over the corners of a face, and where the other body has other cells along the way down from the cut, some of these corners are free. The free part is small, and the contact closes the gap with it at a very large force. Some runs fail. Others end well, and that is worse: the mean pressure on the cut was 1317 MPa where the whole model has 13, and no message. With the default sliding the normal depends a little on free nodes, a part of 2e-4 to 5e-4, and the rule of amendment 4 never acts.

**D11, in place of the measure of D9.** The free part of a gap is the sum of the sizes of its gradient at free unknowns over the sum at all unknowns. Where the held node stands alone on its side it has half of the whole, so the free part is half the free share of the place opposite, and a held body against a wholly free one has 0.5.

- A condition taken at a node (linear cells) is left out when its free part is at most **0.45** and it misses the tolerance: the node is held, and so is at least a tenth of the place opposite.
- A condition that is a mean over faces (quadratic cells) keeps the limit of 1e-6. It takes in free nodes of its own body, closes at a fair force, and those runs are right as they are. The smallest free part found there is 0.4.
- Found in trial runs with bricks: 0.0002 (and 0 where the nodes opposite are held as well) to 0.34 for the conditions that go wrong, 0.64 and more for the others. A limit of 0.25 left one pair of meshes uncured.

**D12, only with `[cut_out]`.** It is an option of the solve, `leave_out_given`, off by default and set by `[cut_out]` alone. This takes back the second point of D9. Every other contact run keeps its bits and its refusal. With `[cut_out]` a run with linear cells that ended well can now give other values, namely where such conditions exist.

**D13, what is said.** `nodes_with_given_gap` also has `area`, the contact area of the conditions left out, in m2, and the line of the run says it beside the area of the whole contact.

The pieces: quarter of the fit, 6 by 6 linear bricks in radius and angle, cut at 10 mm, with 4 rows of cells along the axis in the shaft and 6 in the ring, and the other way round. Each with the surfaces both ways round and with both kinds of sliding, 8 runs. The cut displacements come from a whole model with 6 facets on the quarter and 2 rows per 10 mm. They are compared with a whole model with the cells of the piece. "Deep" is at least 3 cells of the coarser body from the cut. The pressure is the mean of a row of nodes.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| P1 all 8 run, one line each; conditions left out between 1 and the 7 nodes of the cut; their area above 0 and at most half a row of cells | there | D11, D13 | 5 to 7 | exact | code verification |
| P2 `small`: pressure deep in the piece against the whole model; von Mises at the contact likewise | 5 %; 5 % | trial runs | 2 %; 3 % | 2 | solution verification |
| P3 default sliding, the same against the whole model with `small` | 40 %; 12 % | the whole model without a cut varies from 10 to 16 MPa from row to row with this sliding | 25 %; 7 % | 1.6 | solution verification |
| P4 surfaces swapped: mean pressure deep in the piece | `small` 5 %, default 25 % | one contact, two ways to write it | 2 %; 10 % | 2.5 | solution verification |
| P5 `small`: the row on the cut and the one after it, largest pressure of a row over that of the whole model | 1.5 | no force that closes a given gap | 1.1 | 1.4 | solution verification |
| P6 the offset deep in the piece with cut displacements of 3 facets on the quarter, against that with 6 | larger with 3 | the offset is that of the whole model | 8 % and 2 % | 4 | solution verification |
| P7 in `rcfd-fem`: the blocks of N2 without the option | refused, "gap tolerance" | D12 | as said | exact | unchanged default |

Written down without a limit: how far from the cut each row differs by more than 10 % from the deepest one.

N1 to N4 stay, N2 with the option on. Fourth planted fault: the limit of 1e-6 for every condition. P must fail.

Not covered: bricks that differ around a round face. Two polygons with other corners differ there by far more than an interference, with or without a cut. A run that goes on from a kept state in the middle looks for these conditions again and can differ in the last digits.

## Amendment 7, 2027-01-01: one more solve after a condition is left out, and another base; before any hosted run of amendment 6

Found while reading the code. The state at which a condition is left out was solved with its force, and a small part of that force acts on free nodes. Without a further solve the run could take that state as its end, out of balance. So one more solve follows each time; it does not count as an augmentation. No limit changes.

The branch now has request D of the solid line in it (F-1744, F-1758, F-1763). With `sliding = "small"` the normal of a flat face on a round surface is now that of a smooth surface (ADR 1800). The trial runs behind amendment 6 were made without that.

## Amendment 8, 2027-01-01: linear and quadratic cells in place of nodes and means; before any hosted run

With `sliding = "small"` a condition of linear cells is a mean too, over the part of the faces that lies opposite (ADR 1784). D11 told the two kinds apart by "at a node" and "a mean over faces", so as written it left these conditions out never. A local run of the program showed it: pieces of P failed, or had 1265 MPa on the cut. The trial runs behind D11 had one limit for all conditions, so they did not show it.

D11 is meant by cells: **linear cells have the limit 0.45, quadratic cells 1e-6.** The mean of linear cells is taken with weights that leave the node of the condition alone on its own side, so the reason given there holds for both kinds of sliding. That of quadratic cells takes in other nodes of its own body. The numbers found and all limits of P stay.

## Amendment 9, 2027-01-01: a pressure on the cut that is far too high is said; before its code and before any hosted run of P

The rule of D11 leaves out what it recognises. Another cause gives the same wrong pressure without a word: a piece that differs from the finished run, for example in the interference, or quadratic cells, whose conditions stay. In a local run a piece with an interference of 30 um beside a finished run with 20 um ended well with 597 MPa on the cut and 19 further in.

**D14.** With `[cut_out]`, for each contact: the mean pressure of the nodes of the first surface that the cut holds and that bear, against the mean of the second row inside. Held is a node with all three displacements prescribed. The first row is the other nodes of the faces with a held node, the second the other nodes of the faces that touch the first; where there is no second row, the first is taken. Means are by area. Above **2** the run says it in one line, the report warns, and the entry of the contact has `pressure_at_cut` (`mean` and `inside`, Pa). Otherwise nothing is added. The second row and not the first, since the first is disturbed as well. A contact whose pressure really rises towards the cut can give the warning too; the text says what to look at.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| Q1 both means on a strip of faces with given pressures and areas; no second row; no held node that bears | 1e-12 relative; first row; none | by hand | 1e-16 | 1e4 | code verification |
| Q2 no warning in the 8 pieces of P with cut displacements from 6 facets | none | the cut row bears next to nothing | none | exact | code verification |
| Q3 the fit with quadratic cells, 2 times finer, 30 um in the piece and 20 um in the finished run: warning, one line, `pressure_at_cut`; 20 um in both: none | there; not there | D14 | 30 times; 1.3 times | 15; 1.5 | code verification |

Not covered: linear cells in the case of Q3 lose the conditions at the cut by D11, and the run says how large the overlap there is.

### Addendum to amendments 8 and 9, 2027-01-01: local runs

The press fit of P with "small" sliding and 6 facets, 4 and 6 layers and the surfaces both ways round: all four runs end, with 4 MPa on the cut, 12 to 13 in the next row and 13 further in (whole model 13). Deep in the piece the pressure is off by at most 0.3 % and the von Mises stress by 2 %; 1 or 2 nodes are left out. With 3 facets in the finished run: 7 to 12 on the cut, 19 to 30 in the next row, 14 further in; off by at most 9 % and 13 %. None of them gives the warning of D14.

**The second half of Q3 misses.** With quadratic cells and the same interference in both runs the nodes on the cut that bear have 33 MPa and the second row 13: 2.5 times, so the warning comes. The estimate of 1.3 took all nodes of the cut and not only those that bear. The pressure there is wrong, so the measure and the limit stay and the check is an ignored known miss. With 30 um it is 1193 MPa against 17.

Also seen: where the second row bears nothing, any pressure on the cut gives the warning. Of 8 pieces with two contacts one did, with 3 MPa on the cut.

### Addendum 2 to amendment 8, 2027-01-01: single peaks where the two bodies have other facets; local runs

A piece with two contacts and bricks, its cut displacements from a coarse whole run; the first body has 6 cells on the quarter circle of a fillet. Largest pressure of the fit in MPa, by the cells of the other body there, for the default sliding, `small`, and both again with the surfaces the other way round. All cells of the two bodies alike: 111, 77, 99, 78.

| Cells on the other side | default | small | turned | turned, small |
| --- | --- | --- | --- | --- |
| 3 | 3879 | 2583 | 63 | 547 |
| 4 | 2011 | 748 | 72 | 267 |
| 6, other cells on the straight parts | 115 | 74 | 75 | 76 |
| 12 | 133 | 135 | 90 | 88 |

So the peaks come from the different facets in the fillet, not from the cut: they lie in the fillet, and cells that differ only on the straight parts do no harm.

### Addendum 3 to amendment 8, 2027-01-01: the remedy that exists

`drawn_distance = "ignore"` (F-1736, ADR 1792) with `small` takes these peaks away: 80, 70, 74 and 89 MPa for 3, 4, 6 and 12 cells on the other side, turned 64, 70, 76 and 87. The warning of that record comes for 3 and 4 cells, and turned for 4 and 12. It does not come for 12, nor for 3 turned (547 MPa with `small`): there every node of the first surface lies on a node of the second, and only the nodes of the first are measured.

## Amendment 10, 2027-01-01: the finished run needs `small` sliding too; before its code and before its hosted run

**What was found.** Hosted run 53155925919 missed P2 for the von Mises stress: 12.7 to 13.7 % against 5 %, where the same cases had 2 % on a desktop. The piece is not the cause. With default sliding the finished run has several answers on one mesh: with matching bricks and 6 facets its largest von Mises stress at the contact is 92 to 107 MPa, by the number of rows and by the machine, and 90 with `small`; the mean pressure is right in all. The piece takes that over from the cut. So the 8 % and 13 % that addendum 1 and the docs laid to 3 facets come for the most part from the sliding: with `small` in the finished run 3 facets give 0.3 % and 2.7 %.

**N4 misses too.** With equal linear tetrahedra the rule of amendment 8 leaves 2 nodes out of 4 on the cut, where none was registered. In the finished run such a node takes the mean gap of the faces on both sides of the cut, in the piece that of one side, so its given gap is not zero: 2.1 um, or 0.5 um with `small`. The effect on the displacement inside, over the largest: 5.1 % against the finished run, or 1.1 % with `small` in both. The piece is one cell high there, so no row is 3 cells away from the cut. The program before this item ends such a run with an error.

Both checks stay as they are, as ignored known misses.

**D15.** The piece says it. For each of its contacts that the cut touches, or whose first surface is not flat (a face turned by more than 1 degree against another), the report warns where the finished run has a contact and did not use `small`. That is read from `cut_out.case`. Where no case is given and the result has a contact pressure, the warning says that the sliding is not known. A `.vtu` does not name its sliding, and no array is added to it.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 P1 to P6 and Q2 with the finished runs in `small` | as in P and Q | as P | P2 0.2 %, 0.02 %; P3 23 %, 5 %; P4 0.3 %, 3 %; P5 1.0; P6 0.7 | 1.4 and more | solution verification |
| R2 the piece of a finished run with 3 facets in `small`: pressure and von Mises deep in the piece | 5 %; 5 % | as P2 | 0.3 %; 2.7 % | 1.8 | solution verification |
| R3 N1, N3 with the finished run in `small` | as in N | as N | N3 2.7 % to 3.7 % | 1.3 | solution verification |
| R4 the warning of D15: with the case, default and `small`; without the case; a finished run without contact; a flat contact away from the cut | there, not; there; not; not | D15 | as said | exact | code verification |

The estimates are runs of the program on a desktop with cases of the same shapes.

### Addendum to amendments 8 to 10, 2027-01-01: the hosted run

Hosted run 53167825356 (Linux): clippy clean; the new tests 15 of 15 passed; 0 failed in the older tests of contact, unedited, without the three files of recorded bits that only hold on Windows (ADR 1814, ADR 1755); all five planted faults caught. On Windows the cases of P, Q, R and N were run by hand with the built program and hold, apart from the misses below; the tests were not run there.

Largest values over the eight pieces of P on Linux, pieces against the whole model deep inside:

| Finished run | Pressure | Von Mises | Limit |
| --- | --- | --- | --- |
| `small`, 6 facets (R1) | 0.22 % | 0.02 % | 5 %; 5 % |
| `small`, 3 facets (R2) | 0.30 % | 2.7 % | 5 %; 5 % |
| default sliding, 6 facets | 23 % | 4.7 % | 40 %; 12 % |

P4 0.27 %, P5 at most 0.98 against 1.5, P6 at most 0.74 against 1. N3 2.0 to 3.2 % against 5 %. R4 and the first half of Q3 as registered.

**Three checks miss and stay ignored known misses,** and the run has them as failed: N4 (2 nodes left out with equal linear tetrahedra, where none was registered), the second half of Q3 (a warning with the same interference in both runs), and P with the default sliding in the finished run.

**Decision: done** by the rule above, which names A to J. The three misses belong to checks of the amendments. They are open, and no one works on them: a user who takes `sliding = "small"` in both runs avoids the third.

### Correction of the decision, 2027-01-01

**Decision: partial.** The lead's rule is the same for all items: done only if no registered limit was missed, those of the amendments too. N4, the second half of Q3 and P with the default sliding in the finished run missed theirs. What the second half of Q3 means for a user: with quadratic cells the pressure of a contact on the cut itself is too high, 2.5 times the one inside in that case, also when both runs have the same interference. So no value is to be read at the cut.

Size, actual: partial; 0; 0; 0; about 1200.
