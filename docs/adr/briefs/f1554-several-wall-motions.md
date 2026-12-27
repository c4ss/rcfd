# Brief: F-1554, several walls, each with its own motion, on one stretched mesh

Branch: several-wall-motions
Items: F-1554
ADR: 1662
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 165248

The lead gave this work as a message; the agent filed it here. The reading list is the agent's: the files it worked from. `docs/dynamic-mesh.md` (77188 bytes) was read in parts.

## Goal

> F-1554 is registered, written and open as a draft pull request with its hosted checks dispatched, or a registered reason why not is reported.

1. The shape of the case keys: a list of motions, each with its patches and its own expression. The present single form stays valid and bit-identical. What is not covered is refused with a clear message: a patch in two motions, combinations that are not covered.
2. General cases only: two spheres (or two plates) that move apart and past each other in a mesh from a file. A uniform flow stays uniform, the swept volume is exact to rounding. One motion written both ways gives the same bits. The run reports the worst cell and ends with a message that names time and wall before a cell turns over. Tetrahedra from a mesh file with the compressible solver are included. A planted fault is caught.
3. The smallest code that does it, on the present smoothing and motion code. No new crate, tool or mesh builder.
4. No edit of existing tests, goldens, mutation patches or `baseline_hashes.rs`.
5. Tests run hosted only.

Second message of the lead, the same day, before the registration was committed: the acceptance of F-1554 on the roadmap binds. It is quoted in ADR 1662.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-api/src/dynmesh.rs 96453
- crates/rcfd-fv/src/motion_mesh.rs 52282
