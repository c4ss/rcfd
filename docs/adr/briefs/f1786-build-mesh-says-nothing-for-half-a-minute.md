# Brief: F-1786, build-mesh says nothing for half a minute (lead, 2027-01-01)

Branch: build-mesh-silent
Items: F-1786
ADR: 1842
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): todo; 0; 0; 0; 33795

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-mesh/src/surface_volume.rs 4206
- crates/rcfd-mesh/src/surface_remesh.rs 7889
- crates/rcfd-mesh/src/crossings.rs 793
- crates/rcfd-workspace/src/build/surface.rs 4394

## Task (the lead's message, shortened)

> `build-mesh` is silent for about 30 s on a fine pipe. First only measure which step it is, one profile; if it is a loop over all pairs, repair it with equal meshes, otherwise a line of progress. After F-1779.

## Goal

The step named by a profile, and the repair or the line of progress that it calls for, as ADR 1842 states them.
