# ADR 1644: F-1539 registration: a body that stands on a side of the box, or is cut by it

Status: **REGISTERED 2026-12-27, written before any code of F-1539 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1539-body-on-a-side.md` ([the brief](briefs/f1539-body-on-a-side.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch starts from that of [ADR 1631](1631-f1527-registration-large-surfaces-and-sizes-inside-the-volume.md) (F-1527), whose results are not in yet. The item is not on the roadmap on main yet.

Size (agent): done; 0; 0; 0; 60000

## The acceptance

The message gives the item its name and two examples and no numbers. My reading, for the lead to correct:

> 1. A closed body that stands on a side of the box, or goes through it, is cut there, and the rest of the box is meshed: a car on a road, half a car at a symmetry plane, both at once.
> 2. The side keeps its name and has a hole where the body stands.
> 3. What cannot be cut cleanly is refused with its place; no bad mesh is written.
> 4. Without the new key every answer and every byte stays as it is.

**A valve in its port** is met only where the port is itself a side of the box, for a valve that stands in a flat wall. A port of any shape needs the cut of two curved surfaces. That is a larger item, named below.

## What there is

`box` of ADR 1631 refuses a body nearer to a side than `size_min`. No code of the repository cuts a surface by a plane and closes it again, or fills a flat polygon with holes with triangles.

## Design

**D1. Asked for, never by itself.** `box` gets the key `cut`, `true` or `false`; without it nothing changes but the text of the refusal, which names the key. So a wrong unit or a wrong corner does not cut a body unseen.

**D2. The fluid is cut, not the body.** The body is turned (ADR 1623 D3), reversed, and put into a box that reaches beyond the wanted one on the sides the body meets. This is the closed surface of a fluid. It is then cut at each of those sides, one after the other, and closed there by a flat cap with the name of the side. A body at the edge of road and symmetry plane needs nothing of its own: the second cut goes through the first cap like through any other part. The larger box has grid lines on the planes of the wanted one, so its own triangles are never cut.

**D3. One cut.** Which side of the plane a vertex is on is the comparison of one coordinate, so it is exact. A triangle across the plane is cut; the new vertex of an edge is computed once, from the end with the lower number, and gets the coordinate of the plane itself. Triangles in the plane are dropped. What is kept has edges without a partner, all in the plane; with their direction turned they are the rim of the cap. A body that stands flat on the side is the same case as one that goes through it.

**D4. The cap.** The rim falls into closed loops. A loop that runs counter-clockwise, seen from outside, bounds a part of the cap, and one that runs clockwise a hole in the smallest part around it. A hole is joined to its part by a line from its vertex farthest in the first direction to the nearest vertex that it sees, the holes in falling order of that coordinate. Then a corner is cut off as long as there is one: three vertices in a row that turn left and whose closed triangle holds no other vertex.

*Why it ends.* The largest set of lines between the vertices that do not cross divides the polygon into triangles without a vertex on their rim. The neighbours in it form a tree, and a leaf of that tree is such a corner. *Why the line exists.* Every hole farther in that direction is joined already, so a ray from the vertex in that direction meets the joined polygon first; the triangle between the vertex, that point and the end of the edge hit either is free, or the vertex in it that is nearest in angle to the ray is seen. All turns are signs of the exact predicate `orient3d`. If the rim crosses itself, no corner or line is found and the cut is refused.

**D5. Vertices nearly on a side** are put onto it when nearer than `size_min / 100`. A file with 32-bit numbers has a flat bottom that is flat to 1e-7 only, and the cut would leave shreds. The answer gives their number and the largest move.

**D6. The caps are divided** until no edge between two triangles of the sides is longer than `size`, or a 64th of the longest side if that is more, since the remesher takes sizes from the vertices of the input.

**D7. Refused,** at `/params/box`, with the side and the place: a body that ends nearer to a side than `size_min` without meeting it; one that touches a side in a point or along a line only, where the fluid would have no thickness; a rim that meets itself; a side that is covered whole. After the cut the surface goes through the check of ADR 1623 D2 once more. A flat angle between body and side, as under a tyre, gives cells of that angle; if the mesh then breaks the limit of 85 degrees, it is refused as today.

**D8. The answer** gets `surface.cut`: the sides that were cut, the vertices put onto a side, the largest move, and the regions of the file that lie outside the box and so have no patch. In the recipe `cut` stands inside `box` as given.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | 1 | the surface after the cut, a block of 1 x 1 x 0.6 m in a box of 4 x 3 x 2 m: standing on the ground, sunk by 0.2, at the edge of two sides, at a corner of three, through two opposite sides: volume and area of every side | 1e-12 relative | exact geometry | round-off | 1000 | code verification |
| C2 | 1 | a sphere of 1280 triangles and a torus of 1536, cut at 7 heights from both sides: the two volumes together against two boxes less the body, and the sum of the area vectors | 1e-12 relative | the parts make the whole | round-off | 100 | code verification |
| C3 | 2, 3 | C1 and C2: closed, every edge used twice in opposite directions (`surface_faults` empty) and every cap triangle turned outward by the exact predicate | none | D3, D4 | none | exact | code verification |
| C4 | 1 | the flat fill alone: a comb of 40 teeth, 5 x 5 holes, a part inside a hole, vertices in a row: area, and triangles = vertices + 2 holes - 2 for each part | 1e-12; equal | Euler's formula | round-off | 1000 | code verification |
| M1 | 1, 2 | `build_mesh`: the block on the ground of the box, size 0.4: patches, area of the ground 11, volume 23.4, quality; verify | names equal; 1e-10; 85 degrees and 2 %; equal bytes | exact geometry; ADR 1623 D5 | round-off; 80 degrees, 0.5 % | 1000; 4 | code verification |
| M2 | 1 | `build_mesh`: half a sphere of radius 0.5 at a symmetry plane, its centre 0.3 above the ground: patches, quality, volume against box less remeshed body | names equal; 85 degrees and 2 %; 1e-10 | ADR 1623 O1 | 80 degrees, 1 %; round-off | 2; 1000 | solution verification |
| M3 | 3 | a cylinder lying on the ground, radius 0.3, sunk by 0.02, so that body and ground meet at 21 degrees | a usable mesh within 85 degrees, or refused with nothing written; which one is recorded | D7 | not known | none | code verification |
| N1 | 3 | refused: a gap of `size_min / 2`; a sphere that touches in one vertex; a prism on its edge; a block over a whole side; two blocks that meet at a corner on the ground; `cut` that is no true or false | 1003 at `/params/box` (or `/params/box/cut`), folder unchanged | D1, D7 | as stated | exact | code verification |
| N2 | 1 | the bottom of the block off by up to 1e-7 m: counted, and the ground's area | 1e-6 relative | D5 | 1e-7 | 10 | code verification |
| U1 | 4 | the tests of ADR 1631 and 1623 unedited | pass | D1 | pass | exact | unchanged default output |
| U2 | 4 | a body well inside, without the key, with `"cut": false` and with `"cut": true` | one mesh | D2 | equal | exact | unchanged default output |
| G1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

The hosted checks run these tests on Windows. C1 to C4 need no mesh and take below a second each.

**Mutation,** committed: a corner is cut off without a look for other vertices in it. C4 must fail. **Planted, not committed:** triangles in the plane are kept; C1 must fail.

**Tests:** `crates/rcfd-mesh/tests/surface_cut_f1539.rs` (C), `crates/rcfd-workspace/tests/body_on_side_f1539.rs` (M, N, U). **Pages:** `docs/meshing.md`, `docs/mcp-tools.md`.

## Decision rule

**Done** if every row holds and both faults are caught. **Partial** if C, N and U hold and M1 or M2 misses its quality. A miss of C, N or U is **not done**. M3 has no miss but a bad mesh that was written.

## Not covered, and proposed

1. **The cut of two curved surfaces** (a valve in a port of any shape, a mirror on a car as its own file): its own item, the largest of these.
2. **A symmetry plane through a closed volume without a box**, such as a quarter of a valve chamber. The cut of D3 does it; only a parameter is missing. A small item, useful for F-1498.
3. Surfaces that cut themselves are not looked for. Where the rim shows it, D4 refuses; elsewhere the mesher does, as today.
4. A part of the body that stays above the side by less than `size_min` while another part meets it is not found by D7; the mesh there is fine or refused.
5. Wall layers, and moving ground.

## Cost

Within the checks of the pull request, below 10 minutes of tests; my own bound, the lead gave none.

## Amendment 1 (2026-12-27, while the code is written, before any run)

Row N1, "two blocks that meet at a corner on the ground": such a file is refused before any cut, at `/params/file`, since its sheets touch (ADR 1623 D2). In its place stands a torus of radii 1 and 0.3 cut at 0.7 from its axis, where the rim is a figure of eight through one vertex: 1003 at `/params/box`, the side named. The limit is the same.

Row C4, added: the centre of every triangle lies in that triangle only. Without it the committed mutation would pass, because triangles that overlap still have the right number and the right sum of signed areas.

## Amendment 2 (2026-12-27, after the lead's reading of the code, before any run)

A body wholly outside the box gave a mesh of the empty box, and only `regions_outside` told of it. A wrong unit or a wrong corner looks like that, which D1 wants to prevent. **D7 gets one more refusal:** when no region of the file is left inside the box, the call is refused at `/params/box`, with the bounds of the surface and of the box in the text.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N3 | 3 | a block a thousand times too large, one beside the box, one off its corner, one with a face in common with a side from outside | 1003 at `/params/box`, "nothing of the surface", folder unchanged | D1 | as stated | exact | code verification |

N3 counts in the decision rule as N1 does.
