# ADR 1631: F-1527 registration: large surfaces, sizes inside the volume, a box around a body, and vertices that nearly touch

Status: **REGISTERED 2026-12-27, written before any code of F-1527 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1527-volume-sizes.md` ([the brief](briefs/f1527-volume-sizes.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch starts from that of [ADR 1623](1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md) (F-1497), whose results are not in yet. The item is not on the roadmap on main yet.

Size (agent): done; 0; 0; 0; 93000

## The acceptance

> 1. A surface of 50 000 to 500 000 triangles is meshed in a registered hosted time, and one million cells are.
> 2. Requested sizes are met in a box region.
> 3. Today's meshes keep their bits.
> 4. A box around a body and a tolerance that joins vertices are options, off by default, and the answer counts what was joined.

## What there is, from the code

- **The quadratic part.** `SurfaceQuery::closest` compares a point with every triangle. The remesher asks it for every edge it splits and for every free vertex in each of 2 passes of 10 iterations. With n triangles and m vertices kept that is about 20 m n comparisons. `thickness`, for the size by gaps, does the same; `build_mesh` does not reach it, and it stays as it is.
- **The tetrahedral mesher** finds a place by walking from the last one and looks at all cells once a round. That grows faster than the cell count but not with its square. It has not been measured above some ten thousand cells, so it is measured here before anything in it is changed.
- **Sizes.** `SizeField::Box` sets a size on the surface alone, with a jump at the wall of the box. Inside the volume there is one size for everything (`TetOptions::size`), which `build_mesh` does not give.

## Design

**D1. A search tree with the same answer.** The triangles are kept in a tree of boxes, halved at the middle triangle along the longest side of the centres, 8 or fewer in a leaf. A branch is left out when its box is farther than the best triangle so far. Today's answer is the first triangle, in the order of the file, with the smallest computed distance; so of equal distances the lowest number wins, and a branch at exactly the best distance is still opened. The arithmetic for one triangle is not touched.

*Rounding.* The computed closest point can lie a little outside the triangle and so outside its box. The point is `a + v ab + w ac`; the error of `v` and `w` in a triangle of longest edge L and height h, seen from a distance near L, is of the order `eps (L/h)^2`, since the denominator is the square of the area. Each triangle's box is therefore widened by `L min(1, 1e-13 (L/h)^2)` and by `1e-12` of the size of the surface: 450 times that error, and for a triangle without height its whole length. From much farther away than L the error grows, but such a triangle is the closest only if no other is near. This is an estimate and not a proof, so B1 compares the bits.

**D2. Sizes in boxes.** The parameter `regions`: a list of `{min, max, size}` in metres, sides along the axes. The size wanted at a point is `size` inside and `size + 0.5 d` at the distance d outside; the smallest of all regions counts. 0.5 is the growth that the remesher uses already. It holds on the surface, together with the curvature, and in the volume.

*In the volume* a tetrahedron is split when its circumradius is above `h / sqrt(2)`. The reason: a new vertex goes to the circumcentre, and no vertex lies nearer to it than the circumradius (Delaunay). So where the size is constant no new edge is shorter than `h / sqrt(2)`, and an edge is at most twice the circumradius, `sqrt(2) h`: the range lies evenly around h, on a scale of ratios.

*The surface* is fixed when the volume is filled, as today, so a cell at the surface may keep a larger circumradius.

**D3. The cell limit** gets a second lower bound. A tetrahedron with circumradius R has at most the volume `8 sqrt(3)/27 R^3` of the regular one, here `0.1814 h^3`. The part of a region that surely is in the fluid is its volume inside the extent of the surface, less what of that extent is not fluid. The largest region counts. The mesher's own cap on inserted points, 100 for each surface vertex, is raised to 20 for each cell of that bound where this is more.

**D4. A box around the body: the parameter `box`**, `{min, max}` in metres. Six patches `xmin`, `xmax`, `ymin`, `ymax`, `zmin`, `zmax`, the names of the family `box_3d`. The surface must lie inside with a gap of at least `size_min`, or the call is refused; a region of the file with one of these names is refused too. D3 of ADR 1623 turns the body.

**D5. Vertices that nearly touch: the parameter `join`**, a distance in metres. In the order of the file, a vertex goes to the first kept vertex within that distance, else it is kept. No vertex moves farther than `join`. Triangles that lose an edge are dropped. It must be below `size_min`. The answer gives the vertices joined, the triangles dropped and the largest move, and the refusal of an open surface names the parameter.

**D6. In the recipe** the three are recorded only when given, as ADR 1623 asks of every later option.

### Proposed, smallest first (question (a) of the lead)

1. `box`: here. It is one closed shell more in the same call, and a flow around a body needs nothing else.
2. Several files in one call: its own item. It needs a unit and a name for each file, and parts that touch must share vertices, which `join` alone does not give.
3. A body that stands on a side of the box, or is cut by a symmetry plane: its own item. It needs the cut of two surfaces, which the repository does not have.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | 3 | tree against all triangles: point, triangle and weights of 3000 queries each (near, far, on vertices and edges, at places of equal distance) on a sphere, a torus, a cube, a cylinder of 400 slivers, and a surface with needles of 1e-9 | equal bits | the acceptance | equal | exact | unchanged default output |
| B2 | 3 | `surface_remesh`, `octree`, `tetmesh`, `stl_cylinder_in_box`, `stl_no_mesh_f1377`, `tet_linux_f325`, `remesh_rim_edge_f1237`, `remesh_f247`, unedited, and the tests of ADR 1623 | pass | rule 3 | pass | exact | unchanged default output |
| B3 | 3, 4 | without the new parameters the recipe has no new key | none | D6 | none | exact | unchanged default output |
| S1 | 2 | the duct of ADR 1623 (size 0.25) with a region of 1 x 0.6 x 0.6 m in its middle, size 0.05: share of the edges with both ends in the region, `size` or more from its sides, between `h / sqrt(2)` and `sqrt(2) h` | at least 95 % | D2; the 5 % are my own bound | 99 % | 5 | code verification |
| S2 | 2 | the same mesh: largest angle 85 degrees, share above 70 degrees | 85; 2 % | ADR 1623 D5 | 80; 0.5 % | 4 | solution verification |
| S3 | 2 | the region at one end of the duct: mean edge on that patch inside the region over h; verify | 0.7 to 1.4; equal bytes | D2 | 1.0 | 1.4 | code verification |
| X1 | 4 | a sphere of radius 0.5 in a box of 4 x 3 x 3 m: patches, areas of the six sides, volume against box less remeshed sphere; verify | names equal; 1e-12; 1e-10; equal bytes | flat sides; ADR 1623 O1 | round-off | 1000 | code verification |
| X2 | 4 | a box that cuts or touches the body, is inside out, or shares a name; a region without size, inside out, or with an unknown key; `join` at or above `size_min`, 0 or negative | 1003 at the place in the arguments, folder unchanged | D2, D4, D5 | as stated | exact | code verification |
| J1 | 4 | the duct with every vertex of `inlet` moved by less than 1e-6 m: without `join` refused with the name of the parameter; with 1e-5 the counts, the largest move, a closed surface | vertices joined equal those moved on the rim; move below 1.5e-6 m; volume to 1e-5 | geometry | as stated | exact | code verification |
| J2 | 4 | a sliver whose short side is below `join` | dropped, the surface stays closed | D5 | as stated | exact | code verification |
| L1 | 1 | a limit of 1000 cells and a region of size 0.001 | 1004 before the mesh is made | D3 | 1e9 | 1e6 | code verification |
| H1 | 1 | hosted, heavy: a sphere of 81 920 and of 327 680 triangles to a mesh with `size` 0.1, the time of each stage printed | 5 and 20 minutes | my own bound: a user waits that long once | 0.5 and 2 minutes | 10 | solution verification |
| H2 | 1 | hosted, heavy: the duct filled at size 0.027 by one region: cells, time of each stage | at least 1 000 000; 30 minutes | the acceptance; the time my own bound | 1.1 million; 5 minutes | 6 | solution verification |
| H3 | 1 | hosted, heavy: 200 queries on 327 680 triangles, tree against all | 100 times as fast | the acceptance | 5000 | 50 | solution verification |
| G1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

H runs on ubuntu-24.04 in release, one test at a time. The other rows run on ubuntu-24.04 and Windows. If H1 or H2 misses, the stage times say where; a change of the mesher itself is then an amendment, since it must keep the bits.

**Mutation,** committed: of two equal distances the tree takes the one it finds first. B1 must fail. **Planted, not committed:** the size in the volume is not used; S1 must fail.

**Tests:** `crates/rcfd-mesh/tests/surface_tree_f1527.rs` (B1, J2, H), `crates/rcfd-workspace/tests/volume_sizes_f1527.rs` (B3, S, X, J1, L1). **Pages:** `docs/meshing.md`, `docs/mcp-tools.md`.

## Decision rule

**Done** if every row holds and both faults are caught. **Partial** if B, S1, X and J hold and a time of H, or the 2 % of S2, misses. A miss of B1 to B3 is **not done**.

## Not covered

The size by gaps (`thickness`), sizes on named regions of the surface, regions that are not boxes along the axes, prism layers, more than one thread, memory (reported only), and the second and third proposal above.

## Cost

About 2 of 6 job hours, my own bound; the lead gave none.

## Amendment 1 (2026-12-27, before any run of H1 to H3): where the times count, and what a miss means

- **Machine.** GitHub's hosted runner `ubuntu-24.04` for public repositories, release build with toolchain 1.99.0, `--test-threads=1`, no other test beside it. The log names the processor and its cores. The time is the wall time each test measures itself, without the build. No other machine's time counts.
- **One run.** H1 to H3 run once, from a throwaway branch with one workflow file, after the checks of the pull request of F-1527 are green. A run that breaks off because of the runner (no result line of the test) may be repeated once and is reported with the first. A run with a result is not repeated.
- **A miss.** A time above its limit in H1 or H2, or fewer than 1 000 000 cells in H2, makes F-1527 partial, with the stage that took the longest named and a follow-up item proposed for it. H3 below 100 times is the same. A mesh that `check_mesh` rejects in H1 or H2 is a fault of the mesher at that size: also partial, and `docs/meshing.md` then names the largest size that was checked. The job stops after 90 minutes; what has no result by then is a miss.
- **Pages.** `docs/meshing.md` gives no run time and no cell count before that run.
- **Limits** stay as registered.

## Amendment 2 (2026-12-28, before any run of H1 to H3): the order of the runs

The checks of the pull request of F-1527 never gave a result: they were cancelled while they waited for a machine, and the item now goes on in a batch with others. H1 to H3 therefore run before those checks, on the commit of the batch, with F-1534, F-1538, F-1539, F-1542 and F-1606 beside them. The same job first runs the ordinary tests of the two files of this record; if one of them fails, H1 to H3 count for nothing and are repeated after the fault is corrected. Each of H1 to H3 is a process of its own, one after the other. C1 of ADR 1691 runs after them in the same job. Machine, the one run, what a miss means, the 90 minutes and all limits stay as in amendment 1.

Written by Claude Opus 5.6 (`claude-opus-5-6`).

## Addendum 1 (2026-12-28): the ordinary tests on ubuntu-24.04, and H1 to H3

Run [52255680129](https://github.com/c4ss/rcfd/actions/runs/52255680129), commit `622ee7d12` (the batch at `07b3a2fef` with one workflow file more), ubuntu-24.04, AMD EPYC 9V74, 4 processors, 15 GB, toolchain 1.99.0, release. In the logs each of H1 to H3 has "running 1 test" and "1 passed"; none was skipped. This is the one run of amendment 1.

| Id | Limit | Estimate | Measured | Met |
|---|---|---|---|---|
| B1 | equal bits | equal | 0 of 3001 queries differ on each of the five surfaces | yes |
| B3 | no new key | none | passes | yes |
| S1 | at least 95 % | 99 % | 99.99 % of 24 534 edges; mean 0.944 h; 63 762 cells | yes |
| S2 | 85 degrees; 2 % | 80; 0.5 % | 84.47 degrees; 0.013 % | yes, the angle by 0.5 degrees only |
| S3 | 0.7 to 1.4; equal bytes | 1.0 | 0.919 on 188 edges; the test passes | yes |
| X1 | as registered | round-off | passes; 8 388 cells, 69.6 degrees | yes |
| X2 | 1003 at the place, folder unchanged | as stated | passes | yes |
| J1 | below 1.5e-6 m | as stated | 8 vertices joined, largest move 8.1e-7 m | yes |
| J2 | dropped, closed | as stated | 1 vertex joined, 2 triangles dropped | yes |
| L1 | 1004 before the mesh | 1e9 | stopped at a bound of 1.98e9 cells | yes |
| H1, 81 920 triangles | 5 minutes | 0.5 minutes | **0.8 s**: remesh 0.4, fill 0.4; 3 288 triangles left, 5 557 cells, 68.7 degrees | yes |
| H1, 327 680 triangles | 20 minutes | 2 minutes | **2.1 s**: remesh 1.5, fill 0.5; 3 342 triangles left, 5 590 cells, 67.9 degrees | yes |
| H2 | 1 000 000 cells; 30 minutes | 1.1 million; 5 minutes | **1 353 703 cells in 37.4 s**, 0.7 s of a remesh alone; the check of the mesh 3.4 s more; 82.1 degrees; 37 146 triangles on the surface | yes |
| H3 | 100 times | 5000 times | **112 times**: 8.2 ms against 922 ms for 200 queries; the tree is built in 0.078 s | yes, by 12 % only |

**What the figures do not say.**

- H1 reads a large surface but makes a small mesh, since at size 0.1 the remesher leaves some 3 300 triangles. A large surface that also stays fine is not measured; the most triangles that a mesh here kept are the 37 146 of H2.
- The times are of the library calls. Reading the STL file, the recipe and writing the mesh are not in them.
- My estimate for H3 was wrong by a factor of 45. A query in the tree takes 41 microseconds. Of the 200 places many lie well inside the sphere, where all triangles are nearly equally far and the tree can leave out little; this is a guess, I did not measure it. With so little room another run may fall below 100, so no page gives this factor.

**Open:** the same tests on Windows, B2 on this commit, the committed mutation and G1, which are in the checks of the pull request of the batch; the planted fault of S1, which nobody has run. Until then the item is not done. No row that has a result is missed.
