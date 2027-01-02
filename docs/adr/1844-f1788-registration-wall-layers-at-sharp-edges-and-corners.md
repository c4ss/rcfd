# ADR 1844: F-1788 registration: wall layers at sharp edges and corners

Status: **REGISTERED 2027-01-01, before any code of F-1788 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1788-wall-layers-at-sharp-edges-and-corners.md` ([the brief](briefs/f1788-wall-layers-at-sharp-edges-and-corners.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 0; 152545

Layers on named walls ([ADR 1805](1805-f1749-registration-prism-layers-on-the-named-walls-of-a-brought-mesh.md)) stop at a point whose edge or corner is "too sharp for one direction". The triangles round it then have one cell as high as the whole stack ([ADR 1627](1627-f1523-registration-prism-layers-around-any-closed-surface.md), amendment 1), so the y+ there is many times the one asked for. The report names one place for each reason, and the mesh is made all the same. Who compares shapes that differ by a few percent does not want that.

## What was known when this was written

A mesh that is not in this repository was looked at, with the program as it is. Single points of a wall had no layers there, and the wall faces with a y+ far above the rest all lay round them. The smallest possible angle to the worst triangle was worked out for each such point: for one it is within today's limit of 70 degrees, so the direction exists and was not found; for the other it is just above.

## Why a direction is not found

The direction `d` of a point solves `n . d = 1` for the normals `n` of its triangles by least squares. That is exact at an edge and at a corner of three planes. With more planes, or a fine and a coarse side, it is a compromise weighted by angles, and its worst angle can be many degrees above the best one.

At an edge of two planes with the opening angle `t` on the side of the flow the best angle to both is `|90 - t/2|`:

| Opening | 20 | 30 | 40 | 60 | 90 | 180 | 270 | 300 | 320 | 330 | 340 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Angle to the walls, degrees | 80 | 75 | 70 | 60 | 45 | 0 | 45 | 60 | 70 | 75 | 80 |
| Length of the column over the height | 5.8 | 3.9 | 2.9 | 2 | 1.4 | 1 | 1.4 | 2 | 2.9 | 3.9 | 5.8 |

So today edges from 40 to 320 degrees have full layers.

## Ways weighed

| Way | For | Against | Choice |
|---|---|---|---|
| A. The best direction where the least squares one fails, and a limit of 80 degrees in place of 70 | the count holds up to the edge; small; no new kind of cell; edges from 20 to 340 degrees | long leaning columns at very sharp edges | **first** |
| B. One direction for each side of an edge that sticks out, and cells that fill the fan (Garimella and Shephard, "Boundary layer mesh generation for viscous flow simulations", 2000) | columns square to the wall; finer cells round the edge | new points on the envelope, ends of the fan on planes and at corners; only for edges that stick out, nothing for a groove | only if A misses a row; the numbers of A are needed for that decision |
| C. Fewer layers step by step towards the point | no single tall cell | the first cells get taller towards the point or the wall face is above 85 degrees (ADR 1627, amendment 1); y+ rises all the same | no |
| D. Heights that shrink step by step, with the full count | the count and a thin first cell stay | needs a direction | kept as it is (rule of ADR 1627), and with A it reaches the edge |

## Part 1: nothing silent

**D1.** A group in `layers` may have a fourth key: `"incomplete": "stop"` or `"allow"`. Without the key it is `"stop"`. Nothing of `layers` is on main yet, so no use of today changes.

**D2.** *Incomplete* is a point of the group without any layer, for whatever reason: too sharp, no height left in a gap, beside a group that is not plane. A height that gives way, with the count kept, is not incomplete; the report has it as before.

**D3.** With `"stop"` no mesh is written. The refusal has one entry for each place. A place is a set of points without layers, joined by edges, with one reason. It says the groups, the reason, the number of points, the coordinates of the point nearest to its middle, and the size: the diagonal of the box round the triangles that touch it. The refusal comes before the filling where the places are known by then.

**D4.** With `"allow"` the mesh is made. `surface.layers.without` lists the same places as values, and `surface.layers.notes` has a line that warns. A point shared by two groups is refused if one of them has `"stop"`.

**D5.** `rcfd check-mesh` and `rcfd convert` read a `.rcfdmesh` file, so what `build-mesh` made can be checked.

## Part 2: the direction

**D6.** Where today's direction passes its 70 degrees it is taken, so those meshes keep their bits. Where it does not, the direction with the smallest angle to the worst triangle is taken: the middle of the smallest cap round the normals, which two or three of them fix. All pairs and triples are tried. In a plane beside the wall only directions in that plane count, where two planes meet only the line between them. It must be within 80 degrees. Above, the point has no layers as before.

80 comes from the 85 degrees that a mesh may have at most, less 5 for the lean of the neighbours, and from the length of the column: 5.8 heights at 80, 11.5 at 85.

**D7.** At an edge both sides have the height asked. At a corner whose triangles have different angles to the direction they cannot all have it. Then **no first cell is higher than asked**: the height holds for the triangle that is most nearly square to the direction, and the others get less. Such a point is not full; the report names it with a new reason, "one direction for faces that turn far", with the least height.

**D8.** The report has for each wall `area_count`, the area over whose triangles the count asked holds.

`tetrahedralize_with_layers` stays as it is: an existing test holds its bits, and another that it stops at 30 degrees.

## Shapes

Files that the tests write, through `build_mesh` with a size of 0.1 and layers of 0.004, 1.2, 6 on the group `floor`.

- **ridge and groove:** a duct of 2 x 1 x 1. In its floor, across the whole width, a fold with sides of 0.35: a ridge for openings of 210, 240, 270, 300 and 330 degrees, a groove for 30, 60, 90, 120 and 150. Side walls plane and without layers.
- **short ridge, short groove:** the same at 330, 270, 90 and 30 degrees, only from 0.3 to 0.7 of the width, with upright ends. This gives corners of three faces that stick out, that go in, and that do both.
- **cone on a cylinder:** in a round box of radius 1 and height 1 a cylinder of radius 0.12 stands on the floor, and on it a cone that widens to radius 0.3 with a flat top. The rim has 30 and 60 degrees of body, 330 and 300 of flow.
- **too sharp:** the groove with 12 degrees.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | each shape but the last: share of the floor with the full count, as reported and counted: cells of the layers over wall faces | 100 percent; 6 exactly | the lead's request, a full layer at sharp edges | 100; 6 | exact | code verification |
| S2 | each: height of the first cell square to its wall face, twice the distance of its centre | at most 1.05 of the height asked | D7; 5 percent for the centre of a cell with corners of different height | 1.00 | 5 percent | code verification |
| S3 | each: `check_mesh` without errors, no volume below 0, the steepest face | 85 degrees | `Thresholds::non_orthogonality_error`, as L3 of ADR 1805 | 75 to 84 | 1 | solution verification |
| S4 | each: the least height of all layers over the one asked, its reason and place | none, reported | | 0.05 at 30 degrees, 1 at 330 | | code verification (measured only) |
| S5 | laminar flow, Reynolds number 100 on the height of the duct, in ridge 330, groove 30, short ridge 330: the run converges; continuity at the end; largest y+ at the floor | converges to 1e-5; the two others reported | the lead's request, continuity at rest | yes | | solution verification |
| S6 | the groove of 12 degrees with and without `"stop"`; with `"allow"` | refused: one place, with group, reason, points, and coordinates within 0.1 of the middle of the edge; no file written. `"allow"`: a mesh, the same place in `without`, a note | D3, D4 | as stated | exact | code verification |
| S7 | a wrong value of `incomplete`; the recipe keeps the key | refused at its path; kept | D1 | as stated | exact | code verification |
| S8 | `check-mesh` and `convert` on a `.rcfdmesh` file | the same numbers of cells, faces and patches as the mesh in the file | D5 | equal | exact | code verification |
| S9 | rows L1 to L14 and C1 of ADR 1805 except L8, which its amendment 9 changes | hold | nothing else may change | hold | exact | unchanged default output |

**Planted faults,** committed. M1: the limit of the second direction is 70 degrees (S1 must fail). M2: the height at a corner holds for the triangle farthest from the direction (S2 must fail on a short ridge or groove). M3: `"stop"` lets places through (S6 must fail).

## Decision rule

**Done** if S1 to S3 and S5 to S9 hold and the three faults are caught. If S1 to S3 fail only at edges that stick out, way B is built for those and registered by amendment. Any other miss makes the item **partial**, and the default `"stop"` names the places that are left. No limit moves.

## Not covered

- Openings below 20 and above 340 degrees, and corners without a direction within 80 degrees: they stop, and are refused by default.
- A plate that begins within a plane.
- The steep gradient at a kink (F-1747); `surface.layers.kink` tells it as before.

## Amendment 1 (2027-01-01, before any run of the checks)

1. *Quality at the edge,* asked for by the lead: 80 degrees to a face makes thin cells, and they must be usable. One more row, reported beside S1 for each opening. It looks at the cells of the layers over wall triangles that have a neighbour turned by 20 degrees or more.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | each shape of S1, at the edge and in the whole mesh: the steepest face, the least volume, the largest ratio of the volumes of two neighbours | none beside the 85 degrees of S3, reported | the lead's request; no limit, since there is no measurement yet that one could rest on | 75 to 84 degrees at 30 and 330 | | solution verification (measured only) |

2. *The refusal says what to do.* Each place has a remedy for its reason: a group that is not plane is to be split into one group for each plane face, a sharp edge is to be rounded or cut off, elsewhere thinner layers or more room. The last entry names `"incomplete": "allow"`. Row T2 of ADR 1805 asks for the first of them.
3. *S5* uses `linear_upwind_gradient = "point_neighbours"`, the setting for tetrahedra of F-1570 (ADR 1670); the flow row W1 of ADR 1805 did not settle without it (its amendment 10).

## Amendment 2 (2027-01-01, after run 53124788358 and before any run of the new rows)

**What the run gave.** The full count held on the whole floor for every shape that gave a mesh: grooves of 30 to 150 degrees, ridges of 210 to 300, short ones of 30, 90, 270 and 330. The steepest faces were 67 to 84 degrees. Missed:

- *S3, ridge of 330 degrees:* one face at 86.9 degrees, so no mesh, and S5 stopped at the same shape. *S6, groove of 12 degrees with `"allow"`:* one face at 88.8 among the tetrahedra. The refusal itself was as asked. The cause is looked for; its cure comes as an amendment of its own.
- *S2, short ridge of 330 degrees:* a first cell of 1.052 of the height asked; the limit is 1.05.
- *The cone:* the shape was wrong. Its floor began within a plane, which is not covered. The box round it is square now and the floor reaches its sides.
- *L8 of ADR 1805:* the test counted two groups at the sharp edge; its upper end belongs to the top as well, so there are three.

M1 and M2 count as not yet shown: their tests failed without the fault too.

**New rows,** asked for by the lead: a stack that is thicker than what it stands on. The stack is as before, 0.0397 in all, so that the numbers are those of this ADR. All in the duct, across its whole width, sides square to the floor, 0.2 high or deep:

- *narrow ridge:* an upright rib whose flat top is 0.02 wide, half the stack; *narrow groove:* a slot 0.02 wide.
- *rounded ridge, rounded groove:* a fold of 90 degrees whose edge is rounded with a radius of 0.02, in pieces of 15 degrees.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | the four shapes: a mesh with the full count on the whole floor, or a refusal that names the places | one of the two; the full count for both ridges and the rounded groove | the lead's request; in the slot two stacks have 0.01 each at most, a quarter of the one asked | heights of a quarter and less in the slot | | code verification |
| R2 | each: S2 and S3 | as S2 and S3 | as there | | | solution verification |
| R3 | each: the time of `build_mesh` on the runner | 60 s | the lead's request, time is part of the result; another mesher needs less than a minute for a finer mesh of this kind | a few seconds | | code verification |

## Amendment 3 (2027-01-01, after tries by hand of the rows of S and R with a trial program, before the code of D9 to D11 is committed and before any hosted run with it)

The tries used the general shapes of this record and sizes from 0.07 to 0.15. The 330 degree ridge was 0.3 and 0.4 degrees over the limit at the sizes 0.07 and 0.085. The groove of 12 degrees with `"allow"`, and the slot half a stack wide, had a face of 87 to 90 degrees at every size looked at. So had a short ridge of 315 degrees at 0.085 and 0.1. The steep faces lie among the tetrahedra in the thin room between two stacks, or beside a tiny triangle at a crest: there the edges of the surface are long against the room.

**D9, finer where a face is steep.** `volume_mesh` already makes a surface again with smaller edges when the mesh without layers has a face above 85 degrees, or none can be made ([ADR 1760](1760-f1676-registration-the-volume-mesher-ends-with-a-mesh.md)). Now it judges the mesh *with* the layers. The edges become half as long at the triangles nearest to the steep faces and half an edge round them, or everywhere if there are more than 100 such triangles. The same is done where the heights of a group with `"stop"` vanish because a cell would turn over. It ends after three surfaces with layers: then the mesh is refused, with the place and what helps. The lead set that end: a quick refusal is better than a mesh after many tries that is just under the limit. Every further try writes a line that says why, and the report tells the tries where ADR 1760 put them. This is for surface files. In a mesh that the user brings the triangles stay, and a face above the limit is refused with its place as before.

**D10, needles.** The layers ask for the recovery of the surface triangle by triangle, the option of ADR 1851, so that a brought surface with needle triangles can be filled. This line comes in once that record's code is on main.

**D11, a good cell is measured once.** In each round the refinement measured every cell again against the size of the brought mesh, also those found good before. It now keeps the points of each good cell. Points do not move in the refinement, so no mesh changes.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R4 | ridges of 315 and 330, short ridges of 315 and 330, grooves of 12 (`"allow"`) and 30 and the slot of R1, at the sizes 0.07, 0.085, 0.12 and 0.15: cases refused | 0 of 28 | S1, S3 | a few of the groove of 12 and the slot | | solution verification |
| R6 | each case of R4: a mesh, or a refusal that names a place and what helps; the time | one of the two; 60 s | the lead's word above; R3 | as stated | | code verification |
| R5 | D11: the meshes of the tests of F-1749 that compare bytes, and `baseline_hashes` | equal | no mesh changes | equal | exact | unchanged default output |

**Tried by hand with this code,** before the hosted run: the seven shapes of R4 at its four sizes and at 0.1. The short ridge of 315 degrees has a mesh at every size now. Of R4 eight or nine cases will miss: the ridge of 330 degrees at 0.07 and 0.085 (85.3 and 85.4 degrees), the groove of 12 with `"allow"` and the slot at three or four sizes each (87 to 90 degrees, or a named place without layers). Each refusal took at most 40 s with two threads. Shorter edges do not help the ridge, whose columns lean by 75 degrees at the crest. In the groove and the slot the cells between the two stacks stay flat after three tries. So **R4 is a known miss** and is printed, not asserted; R6 is asserted.

## Amendment 4 (2027-01-01, before any result of run 53154264870)

F-1795 comes to main in one pull request with this record and [ADR 1805](1805-f1749-registration-prism-layers-on-the-named-walls-of-a-brought-mesh.md), on the lead's word, so that they do not wait for each other. So the line of D10 is in now. [ADR 1851](1851-f1795-registration-the-surface-recovery-ends-at-needle-triangles.md) has the option itself.

## Addendum 1 (2027-01-01): results of run 53154264870 (`ubuntu-24.04`, this code with that of ADR 1851 and, for the trial, of ADR 1821 and ADR 1835)

| Row | Result |
|---|---|
| S1 | **met:** the full count on the whole floor in all 16 shapes. |
| S2 | **missed in four shapes:** short ridge of 330 degrees 1.052, narrow ridge 1.052, cone of 30 degrees 1.075, rounded ridge 1.079. The others have at most 1.02. |
| S3 | **met:** the steepest faces are 67 to 84 degrees, also in the ridge of 330 degrees that had no mesh before. |
| S4, Q1 | reported in the log of the run. |
| S5 | **missed in the groove of 30 degrees:** the run went to NaN. The ridge and the short ridge of 330 degrees converged after 110 and 105 iterations, y+ at most 0.30. |
| S6 | **missed in its second half:** the refusal is as asked; with `"allow"` one face among the tetrahedra has 88.9 degrees, so there is no mesh. |
| S7 | not reached by the test, which ended at S6. |
| S8 | **met.** |
| S9 | **missed in one case:** the wedge of ADR 1805, brought with a 30 degree edge, has a face of 85.33 degrees (L3). It had 79.08 before the line of D10. |
| R1, R3 | **met:** full count on both ridges and the rounded groove, the slot is refused with its places; 1.5 to 4.4 s. R2 misses S2 as above. |
| R4 | **missed,** 9 of 28 refused: the ridge of 330 degrees at 0.07, the groove of 12 and the slot at every size. |
| R6 | **met:** each refusal names its place and what helps, at most 23 s. |
| R5 | **met.** |

Planted faults: "limit" and "stop" are caught. "height" is not shown, since its test failed without the fault too.

**The cause of S5,** looked for by hand with the program: a pressure that swings with a period of two iterations, the mode of the gradient correction on steep faces of ADR 0084. `rcfd run` names it after 61 iterations and ends the run after 167, and its warning names the cure, `solver.velocity_correction = "face_flux"`. With that the groove converges after 132 iterations and the ridge after 119. First-order upwind does not cure it. So these meshes need that setting.

## Amendment 5 (2027-01-01, after that run and before any run with what follows)

**D12, by triangle only where there are needles.** The line of D10 changed the filling of every surface, and one that had a good mesh lost it. The recovery by triangle is now asked for only if a triangle of the surface is thinner than a tenth of its longest edge. In the boxes of ADR 1851 the usual recovery failed up to a width of 0.08. Every other surface is filled as before D10.

**The missed rows** stay in the tests as they are, each `*_known_miss` and ignored: S2 for the four shapes, S5 for the groove, S6 with `"allow"` for the groove of 12. No limit moves. The tests that run assert S2 for all other shapes, S5 for the two others, the refusal of S6, and S7.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S10 | S5 with `velocity_correction = "face_flux"`, all three shapes | that of S5 | S5 | 120 to 130 iterations | 15 | solution verification |
| S11 | the second half of S6 in a groove of 16 degrees, which is too sharp as well | that of S6 | S6 | one place, 83.5 degrees | 1.5 degrees | code verification |
| S12 | D12: the wedge, L3 of ADR 1805 | 85 degrees | L3 | 79 | 6 | solution verification |

S11 was tried by hand before, with 14, 16, 18 and 342 to 350 degrees; each has a mesh. 12 degrees has none.

## Amendment 6 (2027-01-01, asked for by the lead, before its code and before any run with it)

**D13, heights as made.** For each wall `first_cell` has the least and the largest height of the cells at the wall, measured in the mesh as row S2 does (twice the distance of the centre of the cell from the face), and the place of the largest. It stands beside the height asked. `first` stays: it has the heights of the columns at the points.

**D14, the step to the free cells.** For each wall `step_to_free` has the median and the largest ratio of the height of the tetrahedron above a stack to that of the last layer below it, and the place of the largest. The height of a tetrahedron is four times, that of a layer twice the distance of its centre from the face between them. Nothing is refused by it. In F-1808 heat flux and friction came out too low on fine layers under free cells, and this step is one of the suspects.

**D15, narrow places.** Where a stack is lower because of a narrow gap or because stacks would cross, `narrowed` has the number of points and the settings of a run that such a mesh needs (addendum 1, S5). The page on meshing has them at the top of its section on layers.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S13 | the shapes of S1: the largest `first_cell` against the one that the test measures; `step_to_free` is above 0, its median at most the largest | 1e-12 relative; as stated | D13, D14 | 1e-15 | 1e3 | code verification |
| S14 | `narrowed` in the groove of 30 degrees and in none of the shapes without a narrow gap or a crossing among their limits | as stated | D15 | as stated | exact | code verification |

## Addendum 2 (2027-01-01): results of run 53182292460 (`ubuntu-24.04`, with D12)

| Row | Result |
|---|---|
| S12 | **met,** 83.91 and 84.54 degrees in the two wedges, but at the price below. |
| S11, S7, S8 | **met.** |
| S13, S14 | **met** in the shapes that were made. |
| S3 | **missed:** the ridge of 330 degrees has a face of 86.9 degrees and no mesh, as before D10. |
| S5, S10 | not reached: both begin with that ridge. |
| R4, R6 | not ended: the recovery of the surface ran for more than 1400 s in one case, and the step was cut after an hour. |
| R1, R3, rows L of ADR 1805 | **met.** |

**D12 is wrong.** None of these surfaces has a needle. The surface that is filled is another one: the room that the layers leave, whose triangles shrink where stacks meet, and the finer surfaces of D9. There the usual recovery runs away as in ADR 1851.

Planted faults: "limit" is caught. "stop" failed its test, but after 795 s. "height" is **not caught**: the one shape of its test that it changes, the short ridge of 330 degrees, is among the known misses of S2 since amendment 5.

`step_to_free` is large in all of these shapes: a median of 8 to 15 and at most 26 to 44. The free cells are far higher than the last layer, since the layers end at 0.04 and the surface has edges of 0.1.

## Amendment 7 (2027-01-01, after that run and before the next)

**D12 is withdrawn,** and D10 holds as in run 53154264870: the layers always recover the surface by triangle. So S12 becomes a known miss: the wedge of 30 degrees has a face of 85.33 degrees, 0.33 above the limit of L3, which stays. The test that runs asserts its other rows.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S15 | the four shapes that miss S2: the highest first cell | 1.10 of that asked | a guard against getting worse, so that the fault "height" is seen; no measure of what is good | 1.09 | 1 percent | solution verification |

## Addendum 3 (2027-01-01): results of run 53197233787 (`ubuntu-24.04`, recovery by triangle again)

| Row | Result |
|---|---|
| S1, S3 | **met:** the full count on the whole floor in all 16 shapes, the ridge of 330 degrees included, no face above 85 degrees. |
| S2 | **missed** in the four shapes of addendum 1, 1.052 to 1.079. S15 is **met** there. |
| S5 | **missed** in the groove of 30 degrees, as in addendum 1. The ridge and the short ridge of 330 degrees converge after 110 and 105 iterations. |
| S10 | **met:** with `face_flux` the ridge, the groove and the short ridge converge after 119, 131 and 116 iterations. |
| S6 | the refusal **met**, a mesh of the groove of 12 degrees with `"allow"` **missed.** S11 is **met.** |
| S7, S8, S13, S14 | **met.** |
| S9 | **met** but for the wedge of 30 degrees, 85.33 degrees (S12, **missed**). |
| R1, R3, R5, R6 | **met;** the slot is refused with its places. A refusal takes at most 23 s. R2 misses S2 as above. |
| R4 | **missed,** 9 of 28 refused: the ridge of 330 degrees at 0.07, the groove of 12 and the slot at every size. |

Planted faults: "limit" and "stop" are caught, and the three of ADR 1805. "height" was **not caught** by the short ridge. It changes a height only where the faces of a point do not all turn equally far from the best direction, and that is so on the cone, not on this ridge. The patch names the test of the cone now; the job of the pull request has to show it.

By the decision rule the item is **partial**. Places without layers, and meshes with a steep face, are refused with their place and never silent.

## Addendum 4 (2027-01-02): what an improvement of the free cells would give

Another user improved the free tetrahedra after the layers were in, with other tools, and saw the lowest quality rise from 0.053 to 0.15 and the steepest angle fall from 81.5 to 72 degrees. Here the layers get their final height first and the room between them is filled after that, but the filling is not improved. The mesher has a pass for it (`quality_sweeps`, [ADR 0104](0104-wave41d-tet-sliver-removal.md)), which is off, and no setting reaches it with layers. A program outside the repository switched it on, in a trial merge with the branch of ADR 1835, on Windows with 2 threads. Edges of 0.1, six layers from 0.004. "Lowest quality" is 1 less the largest inverse orthogonal quality of the mesh check.

| Shape | Lowest quality, 0 / 3 / 10 sweeps | Steepest angle, 0 / 3 / 10 | Time in s, 0 / 3 / 10 |
|---|---|---|---|
| groove of 30 degrees | 0.076 / 0.076 / 0.076 | 80.8 / 80.8 / 80.8 | 2.5 / 4.1 / 5.5 |
| ridge of 330 degrees | 0.076 / 0.076 / 0.076 | 84.0 / 84.0 / 84.0 | 1.7 / 2.9 / 6.6 |
| cone of 30 degrees | 0.047 / 0.047 / 0.047 | 84.0 / 84.0 / 84.0 | 3.8 / 5.2 / 9.0 |
| short ridge of 330 degrees | 0.185 / 0.210 / 0.210 | 73.7 / 73.7 / 73.7 | 1.1 / 2.2 / 4.0 |
| ridge of 300 degrees | 0.052 / 0.167 / 0.181 | 84.6 / 65.7 / 77.6 | 1.3 / 2.6 / 4.9 |
| short ridge of 270 degrees | 0.208 / 0.327 / 0.324 | 66.0 / 65.7 / 64.9 | 1.4 / 2.7 / 4.5 |
| rounded ridge of 270 degrees | 0.166 / 0.339 / 0.347 | 70.8 / 63.6 / 63.6 | 1.2 / 2.4 / 4.4 |
| rounded groove of 90 degrees | 0.220 / 0.291 / 0.296 | 70.5 / 63.8 / 63.8 | 4.0 / 4.2 / 6.8 |
| cone of 60 degrees | 0.094 / 0.146 / 0.142 | 82.8 / 76.2 / 76.2 | 3.1 / 6.0 / 16.6 |

A tenth shape, a narrow groove, is refused at this size with and without the pass, because layers would cross.

- The gentler shapes gain in lowest quality, and most of them in the steepest angle. In the three sharpest neither worst value moves.
- Three sweeps do better than ten: ten cost more, and on the ridge of 300 degrees the angle got worse again.
- **No flow was measured.** Whether friction, heat or the number of iterations gain is not known.

The pass becomes an item of its own, F-1833 (ADR 1889), off by default. Nothing of it is in this record's code.

## Amendment 8 (2027-01-02, at the join with the branch of ADR 1745, before any run of both)

ADR 1745 D32 lets the filling turn edges between triangles that are only nearly flat, where a surface cannot be filled as it is. The points stay, but the surface moves between them. `volume_mesh` has that on. Under layers it is off: this record promises that walls and the faces beside them stay, and all its rows were measured without it. The filling without layers, which comes first at each try, has it as ADR 1745 wants.

## Amendment 9 (2027-01-02, after the code of amendment 8 and before any run with it)

A test holds amendment 8. Its shape is the L-shaped part of ADR 1745, S9, with edges of one cell, which the mesher fills without layers only with turned edges. Under layers the filling goes triangle by triangle ([ADR 1851](1851-f1795-registration-the-surface-recovery-ends-at-needle-triangles.md)) and may manage that surface as it is. So a mesh is not wrong by itself; a wall that moved is.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S16 | the part without layers; then with three layers on its held face, on its free surface, and on both, with and without `"allow"` | without layers: edges are turned and a wall face lies more than 1e-7 m from the surface, else the shape shows nothing. With layers: either the refusal that begins with "layers:", or a mesh with no turned edge and every boundary face within 1e-10 m of the surface | the lead's request; the part is 0.048 m long, so 1e-10 is far above rounding | a mesh or a refusal, not known which | | code verification |

Planted fault "turned": `nearly_flat` stays on under layers. It can show only if the filling triangle by triangle gives up on this part. The first run tells; if it is not caught, it is not committed, and the addendum says so.

## Addendum 5 (2027-01-02): results of run 53238254590 (`ubuntu-24.04`, on the join with the branches of ADR 1745 and 1835)

| Row | Result |
|---|---|
| S16 | **met.** Without layers 132 edges are turned and the wall moves by up to 9.8e-5 m. With layers and `"allow"` there is a mesh on the held face and on the free surface, with no turned edge and the walls within 1.4e-15 m. Without `"allow"` both are refused. |
| the tests of F-1749 and of this record | as in addendum 3. |

**The fault "turned" was not caught:** with `nearly_flat` on under layers every number is the same. The filling triangle by triangle managed this part, so the try that turns edges was never reached. S16 therefore shows that the walls stay, not that amendment 8 is what keeps them. The fault is not committed, and the line of amendment 8 stays as a guard without a test of its own.
