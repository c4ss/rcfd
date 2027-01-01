# Brief: F-1593, points on a curved wall stay on it while the mesh is stretched

Branch: curved-wall-slide
Items: F-1593
ADR: 1678
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 165248

The lead gave this work as a message; the agent filed it here. The reading list is the agent's: the files it worked from, beside `crates/rcfd-fv/src/smoothing.rs`.

## Goal

A complaint, in general words: in a round vessel of tetrahedra with `deformation = "smoothing"`, the points of a side wall that is neither moving nor fixed leave the cylinder when the lid moves. The volume of the gas is then wrong, and nothing is said.

1. Find the cause by reading.
2. Points of a patch that may slide stay on its true shape: plane, cylinder and cone, recognised from the starting points or named in the case; for any other shape the starting triangulated surface. Edges between two such patches stay on both.
3. The largest distance of a wall point from its shape is reported during the run, with a warning above a derived limit.
4. Defaults bit-identical; the report and the warning reach a case that asks for nothing, if no stored result changes.
5. It works with several wall motions (F-1554) and fits the variable-density solver on a moving mesh (F-1504) and mesh changes (F-1509).

Checks with closed forms: a cylinder and a cone with irregular triangles whose lid moves; the radius of every point, the volume against the exact polyhedron, a control that fails without the change, a planted fault. Tests hosted only. No push before pull request 1523 is in main. No edit of existing tests.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-api/src/dynmesh.rs 96453
- crates/rcfd-fv/src/motion_mesh.rs 52282
