# Brief: F-1676 (lead, 2026-12-31)

Branch: f1676-steiner-budget
Items: F-1676
ADR: 1760
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): done; 1; 0; 0; 190596

## Goal

/goal Every case of a registered series of general shapes and sizes gets a mesh, or a clear message that names the place, within a bounded time; shapes that worked before keep their mesh byte for byte; the pipe of F-1534 at the size 0.02 is met.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- crates/rcfd-mesh/src/surface_volume.rs 11547
- crates/rcfd-mesh/src/surface_remesh.rs 31558
- crates/rcfd-mesh/src/tetmesh.rs 68823
- crates/rcfd-workspace/src/build/surface.rs 17163
- docs/adr/1444-f1342-registration-the-tet-mesher-repairs-where-the-refinement-runs-away.md 11837
- docs/adr/1468-f1377-registration-the-stl-surface-that-gives-no-mesh-on-linux.md 15955
- docs/adr/1639-f1534-registration-step-and-iges-files-of-the-family-surface-through-the-user-s-gmsh.md 15349

The base is f1534-land at 9c60ebdbb: main 35cb3f8de with the branch of pull request 1514.

## Task, in the lead's words

> The mesher gets an item of its own: F-1676, ADR 1760, "The volume mesher ends with a mesh where it now says 'Steiner point budget exhausted'". First the diagnosis, on general shapes: the pipe at 0.02 as STL and STEP, and a series over the size and over several shapes (box, pipe, bent pipe, sphere in a box, thin plate), how often it fails and where the points pile up. Then the repair, registered before the code. Acceptance: every case of the series gets a mesh or a clear message that names the place within a bounded time, shapes that worked before keep their mesh byte for byte unless the ADR says why not, and the registered F-1534 case at 0.02 is met. No design shapes.

## Standing limits

No edit of an existing test, golden, hash table or mutation patch; no re-recording of `baseline_hashes`; no push to main; tests run hosted only.
