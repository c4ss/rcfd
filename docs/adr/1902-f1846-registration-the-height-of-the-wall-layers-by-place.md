# ADR 1902: F-1846 registration: the height of the wall layers by place, and a table of what was reached

Status: **REGISTERED 2027-01-02, before any code of F-1846 and any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1846-stack-height-by-place.md` ([the brief](briefs/f1846-stack-height-by-place.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): todo; 0; 0; 0; 80513

## What is there already

Read in `crates/rcfd-mesh/src/boundary_layers.rs`, as [ADR 1805](1805-f1749-registration-prism-layers-on-the-named-walls-of-a-brought-mesh.md) and [ADR 1844](1844-f1788-registration-wall-layers-at-sharp-edges-and-corners.md) have it:

- **The height already differs by place.** Each point of the wall has its own. It is at most a third of the distance to the opposite wall, and along the wall it changes by at most 0.5 of the length of an edge, also across the edge between two groups.
- **The height already differs by group.** Each group has its stack. Points on a common edge have the smaller first height, the smaller total and the larger count.
- **In a narrow place the growth gives way, down to 1, and the count stays.** If that is still too high, all layers become lower together, the first one too. So the first height is **not** kept there.
- **The report** has per wall the smallest and largest height, the area with the full stack and the count, and `step_to_free`, the free cell over the last layer: median by number of cells, largest, place. It does not say over how much of the wall a height was reached. A mesh that is only inspected has none of it.

Missing are the table by area, the same for a mesh that is there, a warning, a stack that keeps its first height and growth and gives up layers, and a passage of the first height between two groups: today it jumps from one point to the next.

With the count kept, the last layer of a low stack is hardly higher than the first, while the free cell is not smaller than elsewhere. That makes the ratio large in a narrow place.

## Design, part 1: the table

- **D1, one measure on the mesh.** From each face of a wall the cells are followed away from it, as long as a cell has one face opposite (a prism on a triangle, or a hexahedron). This gives for the face: the number of layers, their height, the height of the last one, and the free cell behind it. The heights are measured as in D14 of ADR 1844: twice the distance of a layer's centre from the face, four times for a tetrahedron or pyramid. Where the cells run through to another boundary there is no free cell, and the patch is left out. So is a patch without a single layer.
- **D2, the table.** For each group `reached` has: `wanted` (the height asked; none if the mesh does not say), `height` and `layers`, each with the smallest, tenth, middle and largest value **by area**, `without` (the area without layers), and `free_over_last` with the middle by area, the largest, its place, and the area above the limit of D4. The tenth is the value below which a tenth of the area lies. A face without layers counts with 0.
- **D3, where.** In the reply of `build_mesh` with layers, in `inspect_mesh` and `check_case_mesh`, and in the output of `check-mesh`, under `layers`. What was wanted is read from the recipe in an `.rcfdmesh` file. No text of a tool changes.
- **D4, the warning.** If the free cell is more than **3** times the last layer over more than **1 percent** of a group's area, a warning names the group, the share of area, the largest ratio and its place. The 3 is the upper end of the usual advice of 2 to 3, as the lead gave it. I looked for an open published source and found none, so it is a convention and not a proven limit. Interpolating between two cells of heights 1 and r has an error of first order in (r - 1)/(r + 1), which is one half at 3. The 1 percent keeps single cells quiet, and a groove of a few percent of the wall still speaks. Addendum 1 of ADR 1844 has medians of 8 to 15 for edges of 0.1 over a stack of 0.04, so most meshes with long wall edges will get this warning. That is meant.

## Design, part 2: the stack by place

- **D5, what gives way.** A group in `layers` may have `"narrow": "growth"` or `"narrow": "count"`. `growth` is what holds today and without the key. With `count` the height at each point stays as today. The number of layers there is the smallest whose full stack, with the first height and growth asked, is at least that high. Then the growth is lowered a little so that the stack ends exactly at the height. So the first height is kept wherever the height is at least the first height, and the top stays as smooth as it is now. Below the first height there is one layer.
- **D6, fewer layers beside more.** Where two points of a wall triangle have different counts, the upper layers close at the point with fewer: the cell there is a pyramid or a tetrahedron. This is what already happens beside a point without layers, now layer by layer.
- **D7, how fast.** The limit on the total height stays 0.5 of the edge length. New, between two groups with different first heights: from one point to the next along the wall the first height grows by at most a factor of **1.5**, starting from the common edge. It is a ratio between neighbours because a solver sees neighbouring cells. Meshes whose groups have one first height do not change.
- **D8, not in this item.** Shorter wall edges where the stack is low. Without them the free cells keep the size of the wall edges, and the ratio may stay above 3 also with `count`. The table shows it.

## Checks

New tests: `crates/rcfd-mesh/tests/layer_table_f1846.rs` (T1 to T3), `crates/rcfd-workspace/tests/stack_by_place_f1846.rs` (the others). Shapes, general ones in units of their own:

- **pipe with a groove:** 24 sides, radius 1, length 4, with a groove round it 0.15 wide and 0.3 deep;
- **step in a bore:** radius 1, from the middle on 0.4, length 4;
- **closing walls:** a channel 4 long and 1 wide whose height falls from 1 to 0.1.

Edges of 0.2, stack of 10 layers from 0.005 with a growth of 1.2 (total 0.130).

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | table of a box of prisms under tetrahedra made by hand, with two stack heights over known shares of the area | every value of the table to 1e-12 | by hand | 1e-15 | 1e3 | code verification |
| T2 | a structured box, and a mesh of tetrahedra alone | no table | D1 | as stated | exact | code verification |
| T3 | a ratio of 2.9 everywhere, of 3.1 over 0.9 percent, and of 3.1 over 1.1 percent of the area | no warning, none, one | D4 | as stated | exact | code verification |
| T4 | the three shapes: the table of the reply against that of `inspect_mesh` of the written file | equal; largest `free_over_last` equals that of `step_to_free` to 1e-12 | D1, D3 | equal | exact; 1e-15 | code verification |
| T5 | the three shapes: the warning | each of them has it | by hand: edges of 0.2 over a last layer of at most 0.026 | ratio of 5 and more | 2 | code verification |
| P1 | `narrow` left out, and `"growth"` | the same `content_hash`; that of the shapes of ADR 1844 as before this item | D5 | equal | exact | unchanged default output |
| P2 | `"count"`: the first height at every point where the total is at least that high, on walls where one direction serves all faces | 1e-9 relative to the one asked | D5 | 1e-15 | 1e6 | code verification |
| P3 | `"count"` in the closing walls: the count at a point against the one by hand from the height there | equal | D5 | equal | exact | code verification |
| P4 | `"count"`, the three shapes: mesh check, steepest angle, volume | no error; 85 degrees; 1e-9 of the volume of the surface | limits of ADR 1844 | 75 degrees | 10 | code verification |
| P5 | change of the total height along every wall edge, also across two groups of different stacks | 0.5 of the edge length, to 1e-9 | the limit that is there | 0.5 | 1e-9 | code verification |
| P6 | pipe whose groove has half the first height of the rest and a quarter of it: ratio of the first heights of two neighbouring points | 1.5, to 1e-9 | D7 | 1.5 | 1e-9 | code verification |
| P7 | the last 0.2 of the closing walls, where the gap is 0.1 to 0.145: middle of the free cell over the last layer by area, with `"count"` over that with `"growth"` | 0.7 | by hand: at a height of 0.033 the last layer is 0.0033 with ten layers and 0.0084 with five; at 0.048 it is 0.0048 and 0.011 with six | 0.4 | 0.3 | solution verification |
| P8 | laminar flow through the closing walls with both, and with half the edges and twice the layers: pressure loss, friction at the narrow end, iterations | none, reported | | not known | | solution verification (measured only) |
| P9 | the tests of F-1749 and F-1788, unchanged | as they are | | as they are | exact | unchanged default output |

**Planted faults,** committed. M1: the values of the table are taken by number of faces, not by area (T1 must fail). M2: `"count"` lowers the growth as before (P2). M3: the first height jumps at the edge of two groups (P6). M4: the upper layers close at the point with more layers (P4 or P3).

**What the page on meshing says.** How to read the table, what the warning means and what helps against it (shorter wall edges, more layers, `"narrow": "count"`), and by how much `"count"` changed the three shapes. About the flow only what P8 shows.

**Order.** Part 1 is a pull request of its own and goes first. Part 2 follows, stacked on it.

**Decision rule.** **Done** if T1 to T5, P1 to P6 and P9 hold, the faults are caught, and P8 is reported. If P7 is missed, the key stays and the page says that it kept the first height but did not help the ratio. If P9 fails at a mesh with two first heights, the code changes, not the test.

## Amendment 1 (2027-01-02, on the lead's word, before any code and any run)

Addendum 1 of ADR 1844 has middle values of 8 to 15 for our own shapes. A warning at 3 would come almost always and soon be ignored.

**D4 is replaced.** The table always gives the ratio, and the page on meshing says that 2 to 3 is the usual advice, without a source. The warning is for what the user does not expect. It comes for a group if more than 1 percent of its area has

- a free cell over the last layer more than **3 times the group's own middle value** (by area, over the faces that have layers and a free cell), or
- **less than half of the height asked.** Faces without layers count here. This part needs the height asked, so a mesh that does not say it has only the first part.

The warning names the group, which of the two it is, the share of area, and the worst place: that of the largest ratio, or of the smallest height. In `free_over_last` the area above the limit is the area of the first part, and `height` gets `below_half` for the second. The factors 3, one half and 1 percent are set by choice.

**D7, whom it concerns.** Layers on named groups are not in main yet, so no mesh of a user changes by it. The text of the pull request says so.

**D8.** Shorter wall edges where the stack is low become an item of their own, F-1848 (ADR 1904). It is registered after part 2 has shown what is left.

**Rows.** T3 and T5 are replaced:

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T3 | by hand, a middle ratio of 2: a ratio of 5.9 over 10 percent of the area, of 6.1 over 0.9 percent, of 6.1 over 1.1 percent; then 0.51 of the height asked over 10 percent, 0.49 over 0.9 percent, 0.49 over 1.1 percent | no warning, none, one; none, none, one; each with its place | amendment 1 | as stated | exact | code verification |
| T5 | pipe with a groove and closing walls: the warning | the groove's group has the part on height, with a place inside the groove; the walls have it with a place where the gap is below 0.2 | by hand: a third of a gap of 0.15 is 0.05, of 0.19 it is 0.063, and half of the height asked is 0.065 | as stated | 0.01 | code verification |
| T6 | straight pipe of radius 1, same edges and stack: no warning. Step in a bore: what it says | none; reported | at radius 1 and 0.4 a third of the way across is more than the 0.130 asked | none | | code verification |

If the groove gets no warning, the lead is asked before anything is changed. In the pipe the groove and the rest are one group in T5, so that the share of area is tested too. Planted fault M5: the height is compared with the group's own middle instead of half of the height asked (T3 must fail).

## Amendment 2 (2027-01-02, with the code of part 1, before it was compiled or run)

**D1, what a free cell is.** Only a tetrahedron or a pyramid on a quadrilateral counts as the free cell behind the layers, since only for these the measure is registered. A group is in the table if at least one of its columns ends at such a cell. So a mesh of hexahedra alone, one cut from a tree of boxes and a mesh of polyhedra have no table. Where single columns of a group run through to another boundary, their height counts and they have no ratio.

**D3, which height was asked.** `inspect_mesh`, `check_case_mesh` and `check-mesh` read it from the recipe of the `.rcfdmesh` file, for a case times its `mesh.scale`. A group that a case has given another shape or that came from another mesher has only what was measured. At most 20 groups are in a reply. `check-mesh --json` gets a key `layers` for a mesh with layers, and its text is as before for every other mesh.

**T4** also compares the text of `check-mesh`, made by the same function, in its number of warnings.

**Planted faults of part 1:** M1 (`area`) and M5 (`middle`). M2, M3 and M4 belong to part 2.

## Amendment 3 (2027-01-02, before any hosted run of part 1)

Asked for by users of a trial build: a wall that is coarse everywhere gets no warning, because nothing stands out, and the middle and the largest ratio alone do not say how much of it is coarse.

**D2, two more values.** `free_over_last` gets `over_5` and `over_10`, each with the `area` where the free cell is more than 5 and more than 10 times as high as the last layer, and its `share` of the whole area of the group, and a `box`: the smallest and largest coordinates of the corners of those wall faces, none if there is no such face. It tells where to look; faces inside it may be fine. The middle value has no place, and the report names none. They are always there, in the replies, in `check-mesh` and in its `--json`. They are no limits and give no warning: by amendment 1 a fixed limit would speak on almost every mesh. 5 and 10 are set by choice.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T7 | by hand: ratios of 4.9, 5.1, 9.9 and 10.1 over 30, 10, 25 and 15 percent of a wall, the rest without layers | 0.5 and 0.15 of the area and both boxes to 1e-12; no warning. A wall with a ratio of 2 has 0, 0 and no box | by hand | 1e-15 | 1e3 | code verification |

**D4, the words of the second warning.** It now says that a place stands out on this wall, and gives the largest ratio, its place, the middle of the wall and the area. What it asks for is unchanged.

**Tried by hand before this amendment:** eight meshes of the shapes of T5 and T6 on Windows, with the code of both parts. T5 and T6 held there.

## Amendment 4 (2027-01-02, with the code of part 2, before it was compiled or run)

**D5, a low stack.** The smallest number of layers whose full stack reaches the height is kept, and the growth is lowered until it ends there. Just above the first height that is not possible: two layers would need a second one of almost nothing. So the growth goes down to **0.6** at the least. This is enough for three layers and more: just above a full stack of n - 1 layers the growth of n layers is at least 0.61 for every growth asked of 1 and above. Between the first height and 1.6 times of it there are two equal layers. So the first height is kept from **1.6 times the first height** on, and nowhere is it larger than asked. 0.6 is set by choice.

Where a group with `"count"` meets one without it, the points on the common edge keep the count.

**D6 is replaced.** Closing the upper layers at the point with fewer of them gives flat tetrahedra on top of the stack, and nobody can tell them from free cells in a finished mesh. Instead a wall triangle has as many layers as its corner with the fewest. The last one reaches the top at each corner, so over a corner with more layers it takes the rest of them. Where the next triangle has more layers, the side between them is split. This is what one cell beside a point without layers does today. For the table a prism may therefore have split sides.

**D7, a single layer.** With a count of 1 the total is the first height, so it passes over with it.

**Rows.** P2, P3, P5 and P6 need the height at single points. They move to `crates/rcfd-mesh/tests/stack_by_place_f1846.rs` with surfaces divided regularly in the test: the closing walls with edges of 0.2, and a box whose floor has a strip of its own group. They look at the plane floor, where the direction is the normal. P1, P4, P7 and P8 are in `crates/rcfd-workspace/tests/stack_by_place_f1846.rs`.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P2 | `"count"` in the closing walls: first height at every floor point with a total of at least 1.6 times the first | 1e-9 relative to the one asked | D5 | 1e-15 | 1e6 | code verification |
| P3 | the same: the layers over a floor triangle against the smallest count by hand of its corners, from their heights | equal | D5, D6 | equal | exact | code verification |
| P5 | change of the total height along the edges of the floor, in the closing walls with both words and in the box with a strip | 0.5 of the edge length, to 1e-9 | the limit that is there | 0.5 | 1e-9 | code verification |
| P6 | box with a strip that has half the first height of the rest, and a quarter of it: ratio of the first heights of two neighbouring floor points | 1.5, to 1e-9, and above 1.4 somewhere | D7 | 1.5 | 1e-9 | code verification |
| P8 | as before; halved edges with layers of half the height and twice as many | none, reported | | not known | | solution verification (measured only) |

P1 compares with the state before by the `content_hash` that a hosted run prints for both states.

**Planted fault M4:** a triangle has as many layers as its corner with the most (P3 must fail).

## Amendment 5 (2027-01-02, after run 53274902335, the first of part 2)

That run was red in four places. No limit changes.

**D7 only with `"count"`.** The test `l_bend` of F-1749 failed: beside a group of half the first height the next row had 0.75 of the height asked, where the test wants 0.99 to 1.01. The decision rule says that the code changes then, not the test. The first height passes over only at points of groups with `"narrow": "count"`. Without the key every group keeps its step, as before this item. P6 uses the key for both groups, and it also checks that without it the step is the whole factor of 2 and of 4.

**P2, P3, P5, P6, the surface of the test.** All side faces were one group, which is not plane, so the build refused it, rightly. Each side is a group of its own now. P3 looks only at triangles whose corners are points of the given surface: a point that the filling puts on the wall lies between two counts, and D5 does not say which it has.

**P4, the volume.** I had compared with the surface file (off by 4.3e-3 and 7.2e-3, the same with both words). The remesher gives the curved wall new triangles, and that surface is filled. The volume is now compared with that of the mesh with `"growth"`, which fills the same surface; the difference to the file is reported. The row asks whether fewer layers leave a gap or an overlap anywhere. Only the surface that is filled can answer that; the file differs from it before a single layer is made. The limit stays 1e-9.

**Planted faults.** None of the three counted in that run, since the test failed without them too. M4 is replaced, because a triangle with the layers of its highest corner gives cells without volume, which the build refuses: now a triangle has one layer less than its corner with the fewest (P3 must fail). A fault counts as caught only if the message names P2, P3 or P6.

**The comparison of P1 with the state before** did not run, for a fault in the script of that run.
