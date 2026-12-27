# Brief: F-1606, single short edges in an imported mesh (lead, 2026-12-27)

Branch: short-edges
Items: F-1606
ADR: 1691
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 120997

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> Found: two tetrahedra with non-orthogonality 89.6 degrees hang on ONE edge of 0.0099 mm on the surface, between cells of 1.4 mm; two bodies crossed almost at a seam. No optimiser of the volume mesh removes it, since both ends lie on corners of the geometry. rcfd names face and place, but not the cause.
>
> 1. When a mesh is refused or warned for a bad cell (check_case_mesh, check-mesh, import_mesh, SV011): if the cell has an edge far shorter than its other edges, say so, with length, place, the patches it lies on, and that finer cells will not help. Which ratio counts must have a reason and be registered.
> 2. An option of import_mesh, close_edges_below = <length in m>, off by default: such edges are joined into one point, in surface and volume. Cells that lose their volume go. Refuse what would change a patch's name or number, fold a cell, tear a corner off a sharp edge, or move a point further than the length. The answer says how many edges, the largest movement, and volume and area before and after. The mesh file given by the person is never changed.
> 3. Look first at what F-232 (surface repair) and the STEP repairs already have, and use it. One function, not two.
>
> Test case on a general shape: a cylinder that meets a cone almost at its seam, a small mesh written by hand or by a script in the test, no engine geometry in the repository. Meshes that import today keep every bit.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-mesh/src/quality.rs 19216
- crates/rcfd-mesh/src/mesh.rs 42213
- crates/rcfd-workspace/src/meshes.rs 43055
