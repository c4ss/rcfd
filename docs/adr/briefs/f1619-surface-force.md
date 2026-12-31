# Brief: F-1619, a load given as a total force on a surface set (lead, 2026-12-27)

Branch: f1619-surface-force
Items: F-1619
ADR: 1700
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 114461

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

Known forces in N (a bolt, a bearing, a thread) must go on named surfaces of a solid case. Today `traction` and `pressure` are per area and `nodal_force` is per node, so the user adds up the triangles of every mesh; a face that came out 7 mm wide instead of 8 mm gives 12 % too little force without a word.

Wanted: a new kind of `[loads.<name>]` with `set` (a surface set) and `force` (3 forces, the total). It acts as the uniform traction force / area, with the area of the mesh by the rule the traction uses, so it reuses that path. The report names for each such load the area used and the resultant put on; for `traction` and `pressure` too if that changes no stored file and no default output. The moment about the area's centre only if cheap.

To settle: an empty set or zero area refused at its key; linear and quadratic faces, shells; load steps, temperature, transient factors and the other analyses that take `loads` (each works or refuses); restricted sets; several meshes with a table of bodies later; large displacements (area of the start, direction fixed).

Checks at least: the sum of the nodal forces is the force; equal to the same traction by hand on flat and curved faces of Hex8, Hex20 and Tet10; the same total on two meshes of one curved surface; a bar against F L / (E A); every refusal; default bits unchanged; one planted fault.

Out: a bearing load that is larger in the middle than at the edge. No existing test is edited.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-fem/src/loads.rs 35981
- crates/rcfd-api/src/solid_case/excluded_sets.rs 12832
- crates/rcfd-api/src/solid_case/load_only.rs 24007
- crates/rcfd-api/tests/solid_case_fan_blade_f593.rs 25128
