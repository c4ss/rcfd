# Brief: F-1740, slopes of a cell field beside tetrahedra whose neighbours lie in one plane

Branch: f1740-slopes-beside-flat-neighbours
Items: F-1740
ADR: 1796
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 93159

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, as a branch.

1. `rcfd_post::surfaces::cell_gradients` has values without bound beside tetrahedra whose neighbours lie in one plane. First: which commands, tools, pictures and reports read these gradients, on which meshes, and would a user notice?
2. The repair: such a cell gets more neighbours, or a gradient only in the directions its neighbours carry, or the plain cell value. A linear field that must come out exactly and a bound for the others show that the choice is right.
3. On cells that are well surrounded today's numbers stay bit for bit. If they cannot, the lead gets the list of tests before the change.
4. Registration before the code.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-post/src/surfaces.rs 30241
- crates/rcfd-post/src/interpolate.rs 10165
- crates/rcfd-post/src/structural.rs 26041
- crates/rcfd-fv/src/point_fit.rs 7221
