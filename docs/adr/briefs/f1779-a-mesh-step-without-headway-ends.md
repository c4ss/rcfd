# Brief: F-1779, a mesh step without headway ends with a message (lead, 2027-01-01)

Branch: mesher-headway
Items: F-1779
ADR: 1835
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): todo; 0; 0; 0; 45020

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1444-f1342-registration-the-tet-mesher-repairs-where-the-refinement-runs-away.md 2959
- docs/adr/1760-f1676-registration-the-volume-mesher-ends-with-a-mesh.md 3610
- crates/rcfd-mesh/src/tetmesh.rs 17732
- crates/rcfd-mesh/src/surface_volume.rs 4206

## Task (the lead's message, shortened)

> Measure first where the time goes (number of points over time, which first try, which cells keep being split), with a mesh small enough for a hosted run. Do not take "the same first try" as the cause before you have seen it. Whether a user can reach it: `build_mesh` and `rcfd mesh` from a surface file and from a Gmsh script. That decides the rank. Wanted end: a step that makes no headway ends with a message that names the place and the reason, and no mesh step is silent for more than about 10 s. A smaller default limit that changes existing meshes needs the maintainer, so first a limit on headway, not on the count. Registered, measured and diagnosed after the combined run; no repair before I have seen the numbers.

## Goal

The numbers and the diagnosis, as ADR 1835 states them.
