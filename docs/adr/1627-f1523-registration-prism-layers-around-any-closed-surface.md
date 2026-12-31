# ADR 1627: F-1523 registration: prism layers around any closed surface

Status: **REGISTERED 2026-12-27, written before any code of F-1523 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/layers-any-surface.md` ([the brief](briefs/layers-any-surface.md)). Rules: `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 10.

Size (agent): partial; 2; 0; 0; 450000

## The item and this part

Layers of given first height, growth and count on chosen named regions of any closed surface, joined to the tetrahedra. Volume, area, names and valid cells are kept. A report says where layers thin or stop, and why. A flat plate made this way gives Blasius friction within 3 percent. Equal input gives equal bits. One project tool and the command line reach it. Meshes made today keep their bits, and a planted fault is caught.

It is built in four parts, one pull request each:

1. **This registration:** a library function for whole closed shells, with the report. A shell is an edge-connected piece of the surface; all of it gets layers or none.
2. Chosen regions beside bare ones on one shell, and the Blasius plate.
3. Sharp convex edges with more than one direction per point.
4. The options on the project tool and the command line. The step from a surface to a volume mesh there is F-1497's; this part follows once it exists.

Parts 2 to 4 get their own registrations. After part 1 the item is partial.

**The angle limit.** The brief asked for at most 70 degrees of non-orthogonality "or a registered and explained exception". The lead accepted on 2026-12-27, for this item: 85 degrees as the hard limit, with a registered bound on the share of faces above 70. The reason: 85 is the error limit of `check_mesh` and what the tetrahedral mesher aims at (ADR 1405), while 70 is its warning limit and was never promised for tetrahedra. This changes nothing for F-234: its sphere at 77.4 degrees against 70 stays a miss.

## What was read

Code at 22f532716: `tetmesh.rs`, `surface.rs`, `inflate.rs`, `octree.rs` and `mesh.rs` where they matter here; ADRs 0107, 0228, 1405, 1444 and 1458 in part; the design M-FAN-B, whose question Q1 recommends the same route.

Papers, read as far as named. No code was taken from anywhere.

| Source | Read | Taken from it |
|---|---|---|
| Tomac and Eller, "Towards automated hybrid-prismatic mesh generation", 23rd International Meshing Roundtable, 2014 (sandia.gov/imr) | sections 3.2 to 3.5 | the order of work: an envelope with the triangles of the wall, a limit on the height from each edge, a height that may go to zero where a prism would invert, envelopes drawn back until none collide, tetrahedra outside, splits of the envelope carried back to the wall. Also its limits: one direction per point, layers on all boundaries |
| Alauzet, Loseille and Marcum, "On a robust boundary layer mesh generation process" | sections II and III | the alternative (below), and the finding that the choice of direction decides how often layers stop early |
| Dyedov et al. 2009, PMC2745959 | sections 1 to 5 | section 3.3: the offset of a point is the least-squares meeting point of its displaced faces; section 5.2: halving a height until all prisms are valid |

**The alternative** pushes the layers into a finished tetrahedral mesh, which is deformed and reconnected as they grow. It always holds a valid mesh. It needs an elasticity solve and a mesher for moving meshes, so it is the larger build. It stays open for shapes where this method stops too often.

## Design

New file `crates/rcfd-mesh/src/boundary_layers.rs`, function `tetrahedralize_with_layers(surface, regions, layers, options, names)`. `tetmesh.rs` is not changed.

**D1. Direction.** For a wall point with outward unit normals `n_f` of its triangles, the offset vector `d` solves `n_f . d = 1` in the least-squares sense, weighted by `1 - cos` of the corner angle (it grows with the angle and needs no library function). The point at height `s` is `w - s d`. On a flat face, an edge and a corner of three planes the solution is exact, so every face gets the same normal height. A term of 1e-5 on the diagonal keeps `d` finite where the normals lie on one great circle, as on a cylinder; it changes a height by about 1e-5 of itself.

**D2. Where one direction is not enough.** If `n_f . d / |d| < cos 70` for some face, the point gets no layers: its column has height 0. For an edge with included angle `a` the lean is `90 - a/2`, so this is every edge sharper than 40 degrees. Part 3 is for them.

**D3. Height.** The total asked is `H = h (g^n - 1)/(g - 1)`. A point gets less when:

- **compression:** the offset edge would keep less than 0.4 of its length along the edge;
- **gap:** the ray along `-d` meets the surface at `t`; then at most `t/3`, which leaves the middle third to the tetrahedra;
- **neighbour:** its height would exceed that of a neighbour by more than half the length of the edge between them;
- **invalid:** a prism is not positive, or the envelope crosses itself: halved, and tried again. Below `H/64` the layers stop at the point.

**D4. Order of giving way.** Growth is reduced first, down to 1; the first height and the count stay. If `n h` still does not fit, all heights shrink together. **The count is never reduced between two points that have layers.** This departs from what I proposed in step 1 (count last, first height kept). The reason: where a layer ends between two columns its last cell is a wedge, whose centre lies about `0.08 L` to the side of the centre of the full prism below (`L` the edge length). With a height `h` between them the angle is about `atan(0.08 L / h)`, above 85 degrees from `L/h` near 140 on, and wall layers have `L/h` of 100 to 1000. If all layers of a column end at the same point, the cells above each other are alike and their centres stay in line. A thinner first cell is on the safe side for the wall distance. The report states the first height reached.

**D5. Validity.** Each prism is cut into three tetrahedra by diagonals chosen from the point numbers, equal on both sides of a shared face, and tested with the exact `orient3d`; the opposite choice of diagonals is tested too. The envelope is tested against itself, bare shells included, with exact segment and triangle tests. If all cells are positive and the wall does not cross itself, the cells cover the inside once: the degree of the map is that of its boundary. The sum of volumes alone would prove nothing here, because it is an identity.

**D6. Tetrahedra, and the way back to the wall.** The inside of the envelope goes to `tetrahedralize` with a tag of its own for every triangle. The mesher hands the tag of a triangle to its parts and exchanges diagonals only between equal tags. So the tags of its output name the parent of each part, no diagonal is exchanged, and the mesher needs no new output. A point it put on an envelope edge or face has weights in the parent; the same weights in the wall triangle and in each layer give its column. The wall keeps its planes. What is lost: the second try with other diagonals on flat faces (ADR 1468) does nothing here.

If the inside cannot be meshed, all heights are halved, at most four times, before the error is returned.

**D7. Report.** Per region: area, share of the area whose three corners have the full layers, smallest and largest first height and thickness, and for each reason the number of points, the smallest height reached and its place. Also cells of each kind.

**D8. Refused, with the reason:** a surface that is not closed or crosses itself (with the place), an unknown region, a shell with only some regions chosen (part 2), a first height, growth or count that makes no sense (growth below 1).

**D9.** Only `+ - * / sqrt` and exact predicates are used and every list has a fixed order. Without regions the function returns the mesh of `tetrahedralize`.

## Shapes of the proof

Each is written by the test as an ASCII STL with one named solid per region, and read back. No mesh family is used.

- **sphere:** radius 0.5 (1280 triangles) in a cube of side 4; layers on the sphere; first height 0.002, growth 1.2, 8 layers.
- **corner:** an L-shaped room of cubes of 0.25 with concave edges, a re-entrant edge and all their corners; layers on all walls; 0.005, 1.2, 6 layers.
- **gap:** a closed box 28 x 28 x 7 with edges of 2 (in mm, the valve gap of F-1497); all walls. (a) 0.29, 1.2, 5 layers: 2.158, fits into 7/3. (b) 0.01, 1.2, 24 layers: 3.93 does not fit; growth must give way. (c) 0.1, 1.2, 40 layers: 4.0 even without growth; the first height must give way, to 7/120 = 0.0583 in the middle.
- **wedge:** an edge of 30 degrees and two of 75, chord 2, span 1, in a box; layers on the wedge; 0.004, 1.2, 6 layers.

## Checks

Tests: `crates/rcfd-io/tests/layers_any_surface_f1523.rs` and, for P1, `layers_scale_f1523.rs` beside it.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | volume, area, names | every shape: mesh volume against the volume of the STL; area of every named patch against its solid; patch names | 1e-10 relative; equal names | acceptance (the lead, 2026-12-27) | 1e-14 | 1e4 | code verification |
| V2 | valid cells | every shape: `check_mesh` without errors, cell volumes above 0, every face at most 85 degrees | 85 degrees | acceptance; `Thresholds::non_orthogonality_error` | 80 to 85 | 1.0 | solution verification |
| V3 | angle share | every shape: share of inner faces above 70 degrees | at most the share in the mesh of the same surface without layers, or 1 percent if that is larger | acceptance ("a registered bound"); the mesh made today | below | 1 | solution verification |
| V4 | angle | sphere and corner: faces between two layer cells above 70 degrees | 0 | acceptance of the brief (70); lean at most 54.7 degrees by D1 | 0 | 1 | solution verification |
| H1 | first height | sphere, corner, gap (a) in the middle, gap (b) everywhere: the distance of the points of each first cell from the plane of its wall face, measured from the mesh | 1 percent of the height asked | acceptance (the lead, 2026-12-27) | 0.1 percent | 10 | solution verification |
| H2 | thinning | gap (c): first height in the middle | 7/120 within 1 percent | D3 and D4 by hand | 0.0583 | - | code verification |
| H3 | count | every shape: layers over each wall face, counted in the mesh; next to a stopped point included | the count asked | acceptance; D4 | equal | exact | code verification |
| R1 | report | wedge: the stopped points are the points of the 30 degree edge, all of them and no others, reason and place named; the wall away from them has the full layers. Gap (b) and (c) name the gap; the sphere has the full layers on all its area | as stated | acceptance | as stated | exact | code verification |
| D1 | same bits | sphere and wedge twice: `content_hash` | equal | acceptance | equal | exact | code verification |
| D2 | today's meshes | no region chosen: `content_hash` of `tetrahedralize` and `to_mesh`; no line of `tetmesh.rs` or of an existing test changed | equal; none | rule 3 | equal | exact | unchanged default output |
| F1 | refused | open surface; two cubes that cross; a region of one side of a box; growth 0.9; an unknown region | an error that names the cause | D8 | as stated | exact | code verification |
| P1 | cost | box with a sphere at about 100 000 and 500 000 cells, with and without layers: seconds, peak memory (Linux), cells | reported; the meshes pass V2 | the lead, 2026-12-27 | not known | none (reported) | code verification |

P1 is read by its growth: if the time per cell at 500 000 is more than twice that at 100 000 (the bound L2 of [ADR 0107](0107-wave42c-tet-quality-pass-default-evaluation.md)), it is reported to the lead as "does not scale", for F-1527. After the first run a P1 test that took more than two minutes is marked `#[ignore]` as a heavy record (rule 7).

**Mutations,** both committed. M1: `d` made a unit vector; H1 must fail on the corner. M2: D2 left out; R1 must fail on the wedge.

**Decision rule.** Part 1 is met if V1 to F1 hold; the item then is partial. A missed row becomes a `*_known_miss`.

**Not covered.** Regions beside bare ones; more than one direction per point; the tools; friction; triangles of a poor wall surface (they are kept, not remeshed); a size field in the volume; equal bits between Windows and Linux for surfaces made with sine and cosine.

## Amendment 1 (2026-12-27, after the first run, before the second): two faults of the design and one of a test

Hosted run 52126241372, on the merge of a8708a0c3, on Windows; shards 1 to 3 were finished, shard 4 was not. Three tests failed. No limit is moved.

| Test | Measured | Cause |
|---|---|---|
| `v_wedge`, V2 | a wall face at 88.8 degrees, limit 85; no inner face above 70; volume off 3e-15 | the design, D4 |
| `h2_the_first_height_gives_way_last` | no layers at all | the design, D3 |
| `f1_refused_with_the_cause` | refused as asked; the text names 'high' and the test wants 'sides' | the test |

**D4, next to a stopped point.** D4 looked at the faces between the cells and forgot the face on the wall. A wall triangle with a corner without layers has a wedge above it, whose centre lies to the side of the middle of its base. With the height falling in a line to 0 the offset is a twelfth of the triangle's altitude `a` for one stopped corner and a sixth for two; the centre is `0.375 h` or `0.25 h` high. The wall face then has the angle `atan(0.22 a/h)` or `atan(0.67 a/h)`. Here `a` = 0.26 and `h` = 0.004 give 88.7 degrees. Every thin first cell fails so.

*Changed:* over such a triangle all levels are **one cell**, as high as all layers together, so `h` becomes `H`. For the wedge the same formula gives 77 degrees. Two such cells share one face, and beside a full column the cell keeps one face for each layer. For two stopped corners 85 degrees hold where `a` is at most 17 `H`; a flatter one is refused by the check of the mesh, as before. Points, volumes and walls stay as they were.

*What it costs:* **the wall cell in this one row of triangles is as high as all layers.** The first height and the count asked hold only over triangles without a stopped corner. `area_full` never counted this row, so the report shows its share. Row H3 therefore reads: the count asked over each wall face without a stopped corner, one cell over each other. That departs from the acceptance "next to a stopped point included" of that row, and the lead should know it.

**D3, when a point stops.** Layers stopped below `H/64`. With 40 layers of growth 1.2, `H` is 734 mm for a first height of 0.1 mm, so `H/64` = 11.5 mm is more than the whole gap. The bound is a guard against useless layers and must not depend on a growth that gives way. *Changed:* they stop below `n h/64`, the height without growth, that is where the first cell would be thinner than a 64th of the one asked.

**F1.** The message names the first region without layers, which is 'high'. The test expects that now.

**Results of the first run otherwise:** the other tests of this file on shards 1 to 3 and the case of 100 000 cells passed. The gap (c) of `v_gap_c` had no layers in that run and tests something only from now on; its angles are not known.
