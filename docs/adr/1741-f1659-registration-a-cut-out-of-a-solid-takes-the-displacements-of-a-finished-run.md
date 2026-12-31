# ADR 1741: F-1659 registration: a cut-out of a solid takes the displacements and temperature of a finished run

Status: **REGISTERED 2026-12-30, written before any code of F-1659 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. The scope is ADR 1738 (branch `scope-solid-gaps`), entry F-1659. Branch `solid-cut-out`. Base: 8d337e2b4 (`lead-batch49-1230`, still being put together).

Size (agent): done; 1; 0; 1; 400000

Acceptance of the item: a case on a finer mesh of a piece of a body takes, on its named cut faces, the displacements of a finished run by the shape functions of the cell each node lies in, and the temperature everywhere. The same mesh cut out gives the stress of the finished run within 1e-8. A field that the elements hold exactly is passed on exactly to another mesh, within 1e-10. A plate with a hole, coarse as a whole and fine in the cut-out, gives the peak stress of the whole plate meshed finely within 2 percent, in a small part of its time. The report compares the stress of both runs on the cut faces, and a cut too close to the hole is named by it. A finished run with contact serves as well. A node outside the finished mesh is refused with its place. A planted fault is caught.

## Settled first: the result file is enough

Read in the code at the base, not measured:

- **Digits.** `rcfd_io::vtk::fe_vtu_string` writes 64-bit values as text in the shortest form that reads back to the same bits. Points, `displacement` and `temperature` lose nothing.
- **Cells.** The file has all cells with all their nodes, mid-edge nodes included, and the points in their undeformed place. The node orders of Tet4, Hex8, Tet10 and Hex20 are those of the library.
- **Missing.** The names of bodies, sets, loads and materials, the reference temperature, and the kind of analysis. Prisms: no `.vtu` is written for them today, so a finished run with prisms can not serve.

So a run writes no file of its own, and results that exist already can be used. What is missing by name comes from the case file of the finished run, if the user names it (D6).

## Design

- **D1, the keys.**

  ```toml
  [cut_out]
  result = "whole/result.vtu"   # required: the .vtu of a finished static run
  surfaces = ["cut"]            # required: the cut faces of this mesh
  distance = 1.0e-5             # optional, m: how far a node may lie outside
  case = "whole/case.toml"      # optional: names what the cut-out left out

  [temperature]
  reference = 293.15
  cut_out = true                # the field of the finished run at every node
  ```

  Both tables have schemas of their own beside the schema of the file, like `[bodies]`. Paths are relative to the case, and the project tools refuse one outside the project as they do for a mesh.
- **D2, the value at a node.** The cell that holds the node is found by a grid of boxes and by solving the map of the cell for the local coordinates. The value is the sum over the shape functions of that cell. No nearest node is used. On the border of two cells of one body both give the same value.
- **D3, a node outside.** Flat and curved faces of one body do not lie on each other. A node outside every cell takes the cell with the nearest point, and the shape functions are continued to the node, so that a linear field stays exact. The distance is that to the nearest point of the cell. Above `distance` the case is refused with the node, its place and the distance. The default is 0.05 of the longest edge of that cell: the height of an arc over its chord is `tan(a/4)/2` of the chord, and that is 0.049 for 16 cells round a circle. The report has the largest distance and how many nodes lay outside.
- **D4, bodies.** Where bodies touch, a place has two displacements. The bodies of the finished run are told apart by their cells: parts that share no node. The centres of the cells of the cut-out at the cut faces say which part belongs to a body of the cut-out, and all its nodes are looked up in that part alone. A body of the cut-out whose centres lie in two parts is refused with a place in each. So two tied bodies, or the two sides of a preloaded section, are cut out as two bodies.
- **D5, the constraints.** Each component of each node of the cut faces is prescribed. A node that also stands in `[constraints]` keeps that value if the two differ by at most 1e-6 of the largest displacement on the cut faces, as on a plane of symmetry; else the case is refused with the node. The constraint needs no other change of the solve: the static and the contact solve take prescribed values for single nodes already.
- **D6, what was left out.** With `case`, the report lists the loads, contacts, ties and preloads of the finished case whose names are missing here, and says of each whether a surface or set of its name exists in this mesh. A different `reference` temperature, or a material of the same name with other values, is a warning. Without `case` the report says that this was not looked at. A finished file with `temperature` and a case without `[temperature] cut_out` is refused, unless `cut_out = false` is written, since the heat strain would be missing.
- **D7, the check of the cut.** For each cell of the cut-out with a face on a cut face, the displacements of the finished run are taken at all its nodes, and the library's own stress of a cell is computed from them, with the materials and temperature of the cut-out. The report gives for each cut surface the difference to the stress of the cut-out: the root of the sum over the cells of volume times squared difference, over the same sum of the stress of the cut-out; and the largest difference with its place. Above 10 percent there is a warning: the cut is too close to the detail, or the finished mesh too coarse there. It is a sign and no bound, and the text says so. The force on each cut surface is in the report as well.
- **D8, refused by name.** Every analysis but `static`; `[fatigue.states]`, `[preloads]` and stages of a loading in the cut-out; the tables that `[temperature]` refuses; `mesh.excluded_sets`; a file that is not an ASCII `.vtu` of one piece, has cells other than the four kinds, has no `displacement`, or has a value that is not finite; the file `*.not-a-solution.vtu`.
- **D9.** A case without `[cut_out]` keeps every byte.

New code: a reader of the file in `rcfd-io`, the search and the shape functions in `rcfd-fem`, the table in `rcfd-api/src/solid_case/cut_out.rs`. No file of the contact changes.

## Checks

New tests only, hosted on Windows and Linux. All meshes are written by the tests. "Difference of stress" is the largest component difference over the largest von Mises stress. Static solves are direct.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 write and read a file of each of the four kinds: points, cells, displacement, temperature | equal bits | digits above | equal | exact | code verification |
| S1 a block with a hole under tension and heat, some of its cells as a mesh of their own, other node numbers; Tet4, Hex8, Tet10, Hex20: difference of stress in all cells | 1e-8 | acceptance | 1e-12, rounding of the solve | 1e4 | code verification |
| S2 S1: the difference of D7 on the cut | 1e-8 | D7 | 1e-12 | 1e4 | code verification |
| E1 a linear displacement and temperature, from each kind to another mesh of each kind, 16 pairs: values at the nodes over the largest | 1e-10 | acceptance | 1e-14 | 1e4 | code verification |
| E2 a quadratic field from straight Tet10 and Hex20 to another mesh: the same | 1e-10 | acceptance; both hold it | 1e-14 | 1e4 | code verification |
| N1 E2 from Tet4 | above 1e-3 | a linear cell can not hold it: `h^2/8` of the second derivative | 1e-2 | 10 | negative control |
| E3 E1 with all nodes of one cut face 1e-3 of an edge outside | 1e-10 | D3 | 1e-14 | 1e4 | code verification |
| H1 a quarter plate with a hole (half width 10 radii) under tension, coarse Tet10; cut-out at 4 radii with the fine cells of the plate that is meshed finely as a whole: peak stress against that plate | 2 % | acceptance | 0.5 %: the coarse plate has the far field | 4 | against a finer solution |
| H2 H1: peak of the coarse plate against the same | above 4 % | the cut-out must be what helps | 10 % | 2.5 | negative control |
| H3 H1: time of the cut-out, look-up included, over that of the fine plate, same threads | 0.25 | "a small part" | 0.1 | 2.5 | cost |
| H4 H1: the difference of D7 for the cut at 4 radii: no warning | 10 % | D7 | 2 % | 5 | behaviour |
| N2 the cut at 1.1 radii on the same coarse plate: the warning at `cut_out.surfaces`, with the value | above 10 % | D7 | 25 %; the least certain estimate here | 2.5 | negative control |
| C1 a press fit of a ring on a shaft with contact; the ring alone cut out with its bore as cut face, same cells: difference of stress | 1e-8 | S1; the contact enters by the displacement alone | 1e-9: the contact solve ends at a residual of 1e-10 | 10 | code verification |
| C2 C1, nodes of the bore: the displacement is that of the ring and not of the shaft | equal to 1e-12 m; the shaft's is more than 1e-6 m off | D4 | interference 2e-5 m | 20 | behaviour |
| C3 half of the fit along the axis, both bodies and the contact given again, same cells: mean pressure against the finished run on that half | 1 % | the tolerance of the contact, about 1e-4 of the interference | 0.05 % | 20 | code verification |
| T1 a hot block that is held everywhere: a finished file, written by the test, with `u = 0` and one temperature; all faces of another mesh are cut faces: the direct stresses against `-E a (T - T0) / (1 - 2 nu)` | 1e-8 | E1 | 1e-12 | 1e4 | closed form |
| F1 S1: the forces on the cut faces, of the constraints and of the loads of the cut-out sum to zero, over the load | 1e-9 | equilibrium | 1e-12 | 1e3 | conservation |
| X1 refusals and warnings, each at its key: a node outside with its place and distance, a body over two parts, a constraint that differs, every entry of D8, a finished field of temperature that is not taken, a path outside the project | all | D3 to D8 | all | exact | input refusal |
| X2 D6 with and without `case`: the lists | as written in the test | D6 | equal | exact | behaviour |
| K1 the existing tests, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted fault MU1: the value of the nearest node is taken in the place of the shape functions; E1 must fail. Planted fault MU2: all bodies are searched for each node, the first found counts; C2 must fail.

## Decision

- All met: done.
- H3 alone missed: partial, with the time as an ignored `*_known_miss`.
- H4 or N2 missed: the warning of D7 is not switched on; the values stay in the report without a judgement, and the item is partial.
- A miss of R1, S1, E1, E2, E3, C1, C2, T1, F1 or X1: not merged. No limit is changed.

## Not covered

A finished run with prisms or shells. A cut-out of a modal, nonlinear or time dependent run. Several load states in one cut-out: one case for each state. A finished run with large rotations: the kind of analysis is not in the file; with `case` such a run is refused. What the detail does back to the whole part: if its stiffness changes much, the displacements on the cut are no longer right, and D7 may not show it.

## Amendment 1, 2026-12-30: nodes away from the cut, and two keys; before any run

No limit is changed. Found while the code was written.

- **D3, only nodes on the cut faces are refused for their distance.** The detail is what the cut-out changes: a fillet that the finished mesh does not have puts nodes where it has no cell. Such a node needs no displacement, only a temperature. It takes the value at the closest point of the body, not continued if it is farther away than `distance`. The report has the number of these nodes and their largest distance under `temperature`. The nodes that D7 needs beside the cut follow the same rule.
- **D6, the opt-out** is `[cut_out] temperature = false` and not `[temperature] cut_out = false`: a table `[temperature]` asks for a `reference`, which a case without heat does not have.
- **D8, also refused:** `[linear_constraints]` and `[rigid_sets]`, which bind nodes that the cut prescribes, and `friction`, whose solve goes through stages.
- **X1** has a node of an added fillet that is taken, beside the node on the cut face that is refused.

## Amendment 2, 2026-12-30: how the tests measure, written before any run

No limit is changed.

- **S1, S2, F1:** the block with a hole is a quarter of a ring from the box generator with `[mesh_map]`, since a case file has Hex20 only there. The cut-out is the inner half of its cells, numbered anew. Pressure on the bore, tension on the outside, and the heat solution of the case between a hot bore and a cold outside.
- **C3:** the mean is that of `contact_pressure` over the nodes of the first surface below the cut. The nodes in the cut plane have faces on one side only in the cut-out, and on both in the finished run.
- **H1 to H3, N2:** hole radius 10 mm, thickness 5 mm, one cell through it. Coarse: 6 cells around the quarter, rings at 1, 2 and 4 radii and 3 more to the edge. Fine: 32 around, 16 equal rings to 4 radii, and 54 beyond, so that none is longer along the radius than those inside. The ring cells of the cut-out are those of the fine plate; for N2 it has 2 rings to 1.1 radii. The peak is the largest von Mises stress at a node on the edge of the hole. The solve is the envelope factor, whose cost grows with the number of rings alone, so H3 is expected near 16/70 = 0.23 and not at 0.1. Each time is the smaller of two runs.
- **F1:** the forces are summed over the nodes once each. The force of a cut face in the report also holds that of a constraint at the nodes they share.

## Amendment 3, 2026-12-31: three corrections of the tests after the first hosted runs

Runs 52862956133 (Windows) and 52862959639 (Linux). All checks with a limit were met. No limit and no code of the library is changed.

- **X1, the reader:** the test put its bad word into the stress array, which was not asked for and is therefore not read. The test failed for that reason. The word now stands among the points.
- **X2, a nonlinear finished run** was refused because its case file lacked `steps`, not because it was nonlinear. The file is now complete, and the test asks for the right reason.
- **X1** also has `[fatigue.states]`, `[reduction]`, and a node outside that a wider `distance` allows, whose displacement goes on linearly. These were written after the first results were known.

## Addendum 1: results, 2026-12-31

Runs 52868644166 (Windows) and 52868647465 (Linux), with the tests of amendment 3. One value stands for both where they agree to the digits shown; else Windows first.

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| R1 write and read | equal bits | equal | yes |
| S1 same cells, stress, worst of the four kinds | 2.6e-14, 2.3e-14 | 1e-8 | yes |
| S2 difference of D7 | 2.3e-14, 2.1e-14 | 1e-8 | yes |
| E1 linear field, worst of 16 pairs | 7.0e-16 | 1e-10 | yes |
| E2 quadratic field from Tet10; Hex20 | 7.6e-16; 1.0e-15 | 1e-10 | yes |
| N1 the same from Tet4 | 1.40e-2 | above 1e-3 | yes |
| E3 linear field, nodes outside, worst of 16 pairs | 7.0e-16 | 1e-10 | yes |
| H1 peak of the cut-out against the fine plate | 1.00e-2 | 2e-2 | yes |
| H2 peak of the coarse plate against it | 5.20e-2 | above 4e-2 | yes |
| H3 time over that of the fine plate | 0.121, 0.089 (first runs 0.135, 0.107) | 0.25 | yes |
| H4 difference of D7, cut at 4 radii | 3.46e-2, no warning | 0.1 | yes |
| N2 difference of D7, cut at 1.1 radii | 2.05e-1, warning given | above 0.1 | yes |
| C1 ring of a press fit, stress | 3.2e-14, 3.0e-14 | 1e-8 | yes |
| C2 distance to the displacement of the ring; of the shaft | 1.4e-20 m; 2.0e-5 m | 1e-12 m; above 1e-6 m | yes |
| C3 mean pressure of half the fit | 1.24e-3 | 1e-2 | yes |
| T1 hot block that is held | 6.0e-16 | 1e-8 | yes |
| F1 sum of the forces | 6.4e-14, 3.0e-14 | 1e-9 | yes |
| X1 refusals and warnings; path outside the project | all | all | yes |
| X2 what was left out | as written | equal | yes |
| K1 existing tests | 11 test files of the solid case and its sandbox: 0 failed (runs 52862956133, 52862959639). All others run in the pull request | 0 failed | so far |

Peaks of H: fine 3.0908e8 Pa, cut-out 3.0599e8 Pa, coarse 2.9303e8 Pa.

What the numbers say beyond the limits:

- H1 is 1.0 % off, twice the estimate. The cells at the hole are the same, so this comes from the coarse plate's displacements at 4 radii.
- N2: with the cut at 1.1 radii the peak was still only 1.7 % off (3.0390e8 Pa), although the warning came. The warning looks at the cut and not at the peak. It is a sign, as D7 says.
- In H, N2, S and C1 no node of a cut face lay outside the finished mesh. Nodes outside are tested by E3, and in a whole case by X1 on flat faces. No case here has a cut that ends on a coarsely meshed round surface.
- H3 was estimated at 0.23 in amendment 2 from the number of rings. It is lower; the cause was not looked into.

Planted faults, each alone in a hosted build (Linux): MU1 failed E1 with 7e-2 to 9e-2 (run 52870924602). MU2 failed C2 with 2.0e-5 m from the ring and 0 from the shaft, and C1 and C3 with it (run 52872113232). An earlier run of MU2 ended at clippy, before any test; the patch was written anew with the same effect.

By the decision above: all met, so the item is **done**, on condition that the other existing tests pass in the pull request.

Size (actual): done; 1; 0; 1; 300000

**For the lead: roadmap entries**

> F-1659: done, ADR 1741. `[cut_out]` in the solid case file: a piece of a part on a finer mesh takes the displacements of a finished static run on its cut faces, and its temperature. The proposal is `docs/roadmap/proposals/1741-F-1659.json`.

> F-1659 is not in the roadmap yet; the proposal can be checked only after the items of ADR 1738 are entered.
