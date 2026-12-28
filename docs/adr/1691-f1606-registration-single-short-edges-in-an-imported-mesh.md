# ADR 1691: F-1606 registration: single short edges in an imported mesh

Status: **REGISTERED 2026-12-27, written before any code of F-1606 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1606-short-edges.md` ([the brief](briefs/f1606-short-edges.md)). Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 10.

Size (agent): done; 0; 0; 0; 120997

## What there is already

- `surface::repair` (F-232) drops triangles without area and duplicates, orients and fills holes. It moves and joins no point.
- The way from STEP (F-1534, not in main) lets the user's Gmsh sew faces. Nothing in rcfd removes an edge there.
- `join_vertices` (F-1538's line of branches, not in main) joins points of a surface by distance alone, before there is a mesh. It would also close a thin gap, which is right for rims of two files and wrong here.
- `TetRemesher` (F-247) collapses edges, but only of tetrahedra, only in a box with planes along the axes, and inside its event.

None closes one edge in a finished mesh with its patches. So there is one new function in `crates/rcfd-mesh`, which works on the mesh with its boundary: the surface is the boundary faces of the same mesh. Parts 1 and 2 use one measure of a short edge.

## What was measured before this registration

By scripts of mine on the 42 tetrahedral meshes of a design project (1 500 to 185 000 cells), which are not in the repository. For each edge: its length over the shortest other edge of all cells that touch one of its ends.

| Meshes | Smallest ratio in the mesh |
|---|---|
| 40 that rcfd accepts | 0.387; the next 0.65; mostly 0.8 to 0.9 |
| 2 that rcfd refuses, both with the same edge of 0.0099 mm | 0.0075 and 0.0080; the next edge in them 0.86 |

The refused face is in both a *boundary* triangle on that edge, with 89.7 and 89.6 degrees; no face inside is above 78. When the two points became one in the script, the worst angle was 70.6 and 72.1 degrees, two cells of 59 293 and of 72 579 were gone, and the volume had changed by 4e-9 of itself. These numbers chose the design, so they are no check of it.

## Design

**D1. Short edge.** `r` = length of the edge over the shortest *other* edge of all cells that touch one of its ends. An edge is short when **`r` is below 0.1**.

- *Why the neighbourhood and not the cell:* the cells of a wall layer have short edges by intent. Beside each stands another of the same length, so `r` is near 1. In a tetrahedron cut from a layer the short edge is alone in its cell, but not in its neighbourhood.
- *Why 0.1:* cells as small as such an edge would be ten times finer in each direction, a thousand times as many in that place, so refining is no answer. And 0.1 is a quarter of the smallest value of a good mesh and thirteen times that of the bad ones.
- *Small clusters:* edges of at most twice the length that hang together with this one, over at most 4 points in all, are not counted as others. Three points in a heap are thus one fault. With more points it is a fine place in the mesh and nothing is said.

**D2. What is told.** A cell is bad when it is beside a face or has a value above a limit of `quality::Thresholds` for angle, skewness, aspect ratio or volume ratio. When the mesh is refused or warned for such cells and one of them has a short edge, `check_mesh` adds one sentence to that error or warning, for the shortest one, with the number of the others:

> an edge of 9.920e-6 (0.0075 of the next shortest around it) hangs on it at (x, y, z), on patch 'port'; both ends lie on the boundary: where two seams or corners of the shape nearly meet, finer cells do not help: move the shape a little, or import with close_edges_below

An edge with an end inside the mesh is told without the part from "both ends". The mesh does not say whether two points are corners of the CAD shape, so the sentence says "where". `check_case_mesh`, `rcfd check-mesh` and the start of a run show it because they show the report; the diagnostic SV011, whose text is fixed in the rule file, gets it appended when it is made. `import_mesh` checks no quality today: it gets the sentence as an entry of `warnings`, and only for a mesh with such an edge. The report has a new field only in that case.

**D3. The option.** `close_edges_below`, a length in metres, above 0. The coordinates of the file may be in another unit, so `length_unit` must be given and not `unknown`; otherwise the call is refused, since a wrong unit is a factor of a thousand. It closes the edges that are shorter than the length **and** short by D1, the shortest first, measured again after each. Edges below the length that are not short by D1 stop the call: they are a wall layer or a fine place, and the length is wrong.

**D4. Which point stays.** Rank of a point: 2, a corner, where lines meet, end or number other than two; 1, on a line; 0, elsewhere on the boundary; inside below all. A line is an edge between two patches or with more than 40 degrees between its boundary faces, the default `feature_angle` of `build_mesh`. The point of higher rank stays where it is; at equal rank the one with the lower number, and if that folds a cell, the other. No new place is computed, so points on a plane of symmetry stay on it exactly. In the measured case one end is a corner, with three lines of 48 to 65 degrees, and the other lies on a smooth face, where the largest angle is 10 degrees. So it is allowed, and the corner stays.

**D5. What goes.** A face that keeps fewer than three points. A cell of which two faces are left with the same points: the two become one, which is a boundary face if one of them was. Numbers of points, faces and cells close up in their order; zones and node sets follow.

**D6. Refused,** with edge, place and reason (1003), and nothing written. One edge that cannot be closed stops the call; a half-repaired mesh is not made.

| Reason | Test |
|---|---|
| a corner or a sharp edge would be torn | two points of rank 1 or 2 where the edge between them is not itself a line |
| a point would move too far | its way from its place in the file, over all steps, above the length |
| a cell would fold | a cell without positive volume, or a face whose normal turns by 90 degrees or more |
| a patch would change | a patch without faces; a cell that would go and has two boundary faces |
| the mesh would not be whole | `Mesh::validate`; two faces with the same points on cells that stay |
| not possible here | a point on a periodic patch; a solid deck |

**D7. What is written.** `meshes/<name>.rcfdmesh`, the native file, since a changed mesh is not the person's file any more. The name defaults to that of the source with this ending. The source is read only. The sidecar keeps source and hash and gets `closed_edges`. The answer has the same object: `below`, `edges`, `cells_removed`, `largest_movement`, `volume` and `area` as `[before, after]`, in metres and their powers, and `places`, at most 10. Then the mesh is checked again, so a cell that is still bad is in `warnings`.

**D8. Off by default.** Without the option files, sidecar and answer have today's bytes, but for the warning of D2.

**D9. The text of the tool.** One property of `import_mesh`: `"close_edges_below":{"description":"joins edges shorter than this (m) into one point","type":"number"}` with its comma **103 bytes**. The lead's count is 98 705 with what is promised and 314 for F-1597: 99 019. With this **99 122 of 99 200**. The list is a golden, so this is a patch for the maintainer.

## The shape

A body of revolution: a cylinder of radius 1 m from z = 0 to 2 and a cone down to radius 0.5 at z = 4; 12 sectors, 3 rings, 10 layers, each prism in 3 tetrahedra. Patches `cylinder`, `cone`, `bottom`, `top`. All faces are below 70 degrees (69.2).

*The fault* is put in by the reverse of the repair: the point where a sector's edge crosses the seam is split into two points 0.004 m apart, and the cells between them are added. This is what a mesher makes where a second seam passes there. In my script such splits give up to 168 degrees with positive volumes. **The exact answer is therefore known: the body before the split.** The point that is split has the lower number and lies on the seam; the cells around it are divided so that the new point lies on `cone` alone. So the old point must stay.

*Variants:* the split at a point on `cylinder` alone, at one inside, and between two sharp lines; a prism layer 0.004 m high on `bottom`; one hexahedron block with a short edge.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | 1 | the split body: the report's error has the sentence; length, place and patches | length and place to 1e-12 m; the patches of both ends named | D2; construction | equal | exact | code verification |
| E2 | 1 | the body itself; the body with the prism layer, whole and cut into tetrahedra; a cell flattened without a short edge | no sentence | D1 | `r` of 0.5 to 1 | 5 | code verification |
| E3 | 1 | edges with `r` of 0.099 and 0.101; a heap of three points | told; not told; told once | D1 | as stated | exact | code verification |
| E4 | 1 | the sentence in `check_case_mesh`, `rcfd check-mesh`, SV011 and the `warnings` of `import_mesh` | in all four | the brief | equal | exact | code verification |
| J1 | 2 | the split body closed: points, faces, owners, neighbours and patches against the body | equal bits, faces as sets with their cells | the exact answer | equal | exact | code verification |
| J2 | 2 | J1's answer: edges, cells removed, movement, volume, area | 1; the cells added; 0.004 m to 1e-12; volume and area of both bodies to 1e-12 relative | construction | equal | exact | code verification |
| J3 | 2 | the angle before and after | above 85; below 70 | the shape | 168; 69.2 | 1.01 | solution verification |
| J4 | 2 | on `cylinder` alone; inside; the hexahedra; two splits in one mesh, one of them a heap of three points | whole mesh; volume changed by less than edge times the area of the faces around it | D5 | 0.1 of it | 10 | code verification |
| J5 | 2 | a run of 5 iterations, laminar, on J1's file | ends; the flow out equals the flow in to 1e-6 | conservation | 1e-9 | 1000 | code verification |
| R1 | 2 | each row of D6, built for it | 1003 with the reason; the project's folder unchanged | D6 | as stated | exact | code verification |
| R2 | 2 | the prism layer with a length above its height; no `length_unit`; 0, negative, a text | refused, folder unchanged | D3 | as stated | exact | code verification |
| R3 | 2 | the source file after every call | equal bytes | the brief | equal | exact | code verification |
| R4 | 2 | the same body in mm with `length_unit` `mm` | the answer of J2 to 1e-9 | D3 | 1e-15 | 1e6 | code verification |
| N1 | 2 | imports without the option of the meshes of `mesh_f272` and `import_report`'s tests, unedited; a mesh without a short edge: files, sidecar and answer against those of main | equal bytes | the brief | equal | exact | unchanged default output |
| T1 | 2 | `tool_list_size_f1463` with the maintainer's patch | 99 200 bytes | ADR 1599 | 99 122 | 1.0008 | unchanged default output |
| C1 | 1 | time of the check for short edges against `check_mesh` on 1e6 tetrahedra | reported | none | 20 % more, and only where a cell is bad | none | solution verification |
| G1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

**Tests:** `crates/rcfd-mesh/tests/short_edges_f1606.rs` (E1 to E3, J1 to J4, the library half of R1), `crates/rcfd-workspace/tests/close_edges_f1606.rs` (E4, J5, R, N1), C1 as an ignored record. **Mutation,** committed: the point of lower rank stays; J1 must fail. **Planted, not committed:** the merged face of D5 stays inside although one half was on the boundary; J1 must fail. **Pages:** `docs/mesh-import.md`, `docs/mesh-quality.md`, `docs/mcp-tools.md`.

**Not in the repository, reported once:** the two refused meshes of the design project, each through the option with 2e-5 m. I expect one edge closed and at most 70.6 and 72.1 degrees.

## Decision rule

**Done** if E, J, R and N1 hold. If the maintainer does not approve D9's text, the option works and is on the page but not in the tool list, and the item is partial. The ratio of 0.1 is not changed after a run; a good mesh that is told of a short edge, or a bad one that is not, is recorded as a miss.

## Clashes with branches that are not in main

- `surface-to-volume` (PR 1505) and `cad-into-surface` (PR 1514): `crates/rcfd-workspace/src/meshes.rs`, a few lines at the start of `import_mesh`; the page `docs/mesh-import.md`.
- `surface-to-volume`: the golden `tools_list_project_f270.json`, one line for the whole list, as every change of a tool's text. The patch for D9 is made on main after it.
- `volume-sizes`, `body-on-side`, `symmetry-plane`, `several-files`, `engine-valve-flow`: none in the code.

## Not covered

Short edges in the family `surface` of `build_mesh` before the mesh is made; thin gaps and narrow faces without a short edge; a seam that is moved to where it belongs; a command-line twin of `import_mesh`, which does not exist today; cells with two short edges that are not in one heap are closed one after the other and not as one.

## Cost

No run above a minute but C1 and the hosted checks.

## Amendment 1 (2026-12-27, written before any code and before any run)

- **D6, what a refusal says.** Besides edge, place and reason it names the length that would have been needed, or the edge that stopped the call, and what the person can do instead: move the shape a little, a larger length, or, for a wall layer or a fine place, a smaller one.
- **D6, two more rows,** found while the code was planned. *No edge is below the length:* refused, with the length of the shortest edge; a file with nothing closed would look like a repair. *Both ends lie on the boundary and the edge does not* (it crosses a thin gap of the shape): refused as "the mesh would not be whole", since the two walls would touch in one point. R1 has both.
- **D2, which message gets the sentence.** The first one, in the order angle, skewness, aspect ratio, volume ratio, of which a bad cell has a short edge, so that "hangs on it" is true. SV011 is about the angle and gets it only from the angle.
- **D5, order.** `Mesh::validate` asks for faces inside in the order of their two cells. A joined face stands where its new cells put it; all others keep their order.
- **D9** is approved by the maintainer as written (point 57). Its commit is separate and the last, after the merge with main.
- **The two meshes of the design project** are read as copies in a scratch folder.

## Amendment 2 (2026-12-27, with the tests, before any run of them)

- **The split.** The one that gave 168 degrees has a face *inside* above 90 degrees, and `Mesh::validate` refuses such a mesh, so no file of it can be read. Found while writing the fixture, by the script. The split used is along (0, 0.2, 1), the cells divided by the plane of elevation 30 and azimuth 315 degrees: worst angle 89.6, on a boundary face as in the two meshes of the design project, none above 69.2 inside, two cells added. The estimate of J3 is so 89.6 before; its limits stay.
- **J4, two more shapes.** *One end on the boundary, the other inside:* in J1 no face that becomes one is on the boundary, so only this shape sees the planted fault "the joined face stays inside", and J4, not J1, must fail for it. *A flat heap of three points* under one top. Where a point of the body was split, the body itself is the limit, which is stricter than the one registered.
- **R1.** Each row of D6 has a shape of its own, mostly a fan of tetrahedra over a flat base. Not built: two faces with the same points, two cells with two common faces, and a cell of which `Mesh::validate` says that it is not whole. The code refuses them; no test shows it. The solid deck is refused in `import_mesh` by the file's format, also without a test.
- **E1 to E3** ask with a limit of one degree as well, so that nearly all cells are bad and all edges are asked.
- **E4** for `rcfd check-mesh` is `crates/rcfd-cli/tests/short_edge_f1606.rs`, since only that crate has the program. The shapes are shared: `crates/rcfd-mesh/tests/f1606/mod.rs`.
- **N1** compares the source's copy byte for byte and the keys of the answer and of the sidecar with those of main; the values are held by the unedited tests of `mesh_f272` and `import_units_f1024`.
- **Cost of D2 in an import:** `import_mesh` now makes the mesh check once, about a second for 70 000 cells in a debug build.

## Addendum 1: the two meshes of the design project (2026-12-27, one run on the lead's word, debug build, copies in a scratch folder)

| Mesh | Cells | Worst angle | Accepted | Edges closed | Movement | Volume, relative |
|---|---|---|---|---|---|---|
| first | 59 293 to 59 291 | 89.67 to 70.59 | no, then yes | 1 | 9.92e-6 m | +5e-9 |
| second | 72 579 to 72 577 | 89.64 to 72.07 | no, then yes | 1 | 9.92e-6 m | +4e-9 |

As expected before the run: one edge, at most 70.6 and 72.1 degrees. The report of each names this edge and the patch before. With 5e-6 m both are refused and the edge's length is named; with 5e-3 m both are refused at an ordinary edge of 0.74 mm. No test of this item has run yet.

## Amendment 3 (2026-12-27, before any run of the tests)

R1 gets a row for the solid deck: a CalculiX deck of the repository with the option is refused with 1003 and nothing is written. **Not covered by a test,** though the code refuses them: a closed edge after which two faces have the same points, two cells share two faces, or `Mesh::validate` finds a cell that is not whole. I found no small valid mesh that comes to one of these and not to an earlier refusal.

## Addendum 2 (2026-12-28): C1 and T1

Run [52255680129](https://github.com/c4ss/rcfd/actions/runs/52255680129), commit `622ee7d12` (the batch at `07b3a2fef` with one workflow file more), ubuntu-24.04, AMD EPYC 9V74, 4 processors, toolchain 1.99.0, release.

- **C1** (no limit, reported): 999 900 tetrahedra. The whole mesh check takes 0.82 s with the usual limits, where no cell is bad and no edge is looked at. With a limit of one degree, so that nearly every cell is bad, it takes 3.52 s: **2.7 s more, 4.3 times the time**. My estimate of 20 % was wrong for this extreme. A mesh with a few bad cells lies between the two; that is not measured. In both no short edge is told, which is right for this body.
- **T1:** the tool list has **98 116 bytes of 99 200** on this commit, with the 103 bytes of D9. The 99 122 of D9 counted texts of other items that are not in this commit.
- Clippy with warnings as errors passes for `rcfd-mesh`, `rcfd-workspace`, `rcfd-api`, `rcfd-mcp` and `rcfd-cli` with their tests, so the tests of this item compile.

**Open:** E1 to E4, J1 to J5, R1 to R4 and N1 have not run anywhere yet, nor the committed mutation and the planted fault.
