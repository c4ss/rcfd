# Brief: F-1523, prism layers around any closed surface in the general mesher

Branch: layers-any-surface
Items: F-1523
ADR: 1627
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 150461

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal Layers of given first height, growth and count on chosen named regions of any closed surface, joined to the tetrahedra, driven from one project tool and the command line; part 1 as a library function in a draft pull request.

## Task

1. Volume and area kept (1e-10), every cell valid, regions and names kept, a report where layers thin or stop and why, a flat plate with Blasius friction within 3 percent, equal bits on repeated runs, meshes of today unchanged, a planted fault caught.
2. Proof shapes: a sphere, a body with a sharp edge, a thin gap, a concave corner, each an STL with named regions made by the test and no mesh family.
3. Accepted by the lead on 2026-12-27: the envelope method; whole closed shells first; 85 degrees as the hard limit with a registered bound on the share above 70, in place of 70; the first height within 1 percent where the gap does not limit it.
4. Any change in the tetrahedral mesher is opt-in or proven neutral. Time and memory at 100 000 and 500 000 cells are measured in the hosted test; if they do not scale, say so for F-1527.
5. The step from a surface to a volume mesh in the project tools is F-1497's. Published algorithms only, no code from anywhere.

## Reading list

- docs/process/agent-rules.md 16513
- docs/designs/m-fan-b.md 26740
- crates/rcfd-mesh/src/tetmesh.rs 68823
- crates/rcfd-mesh/src/surface.rs 30509
- crates/rcfd-mesh/src/inflate.rs 7876
