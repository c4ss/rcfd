# Brief: F-1424 (lead, 2026-12-25)

Branch: f1424-compressible-passage
Items: F-1424
ADR: 1540
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 88237

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1424 meets its acceptance text in docs/roadmap.json, handed back as a draft pull request against main with green checks, or the rows it misses are stated with their causes.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1531-f1413-registration-a-rotating-zone-in-the-compressible-solver.md 20852
- crates/rcfd-fv/src/geometry.rs 12894
- crates/rcfd-fv/src/rotating_zone.rs 6868
- crates/rcfd-api/src/comp.rs 30304

The agent also read parts of `crates/rcfd-fv/src/compressible.rs`, `crates/rcfd-fv/src/sources.rs`, `crates/rcfd-fv/src/gradient.rs`, `crates/rcfd-api/src/sources.rs` and `crates/rcfd-api/src/mixing_run.rs`.

## Task

> Rotationally periodic patches in the compressible solver, also inside an mrf zone, so that one blade passage stands for the whole row. Reuse the coupling of the incompressible solver. Vectors, gradients and stress tensors that cross the seam are turned, scalars not. Prove apart from each other: a uniform or solid-body state stays exact across the seam; one passage equals the full circle cell by cell as the same discrete problem, with the mesh of the circle built by turning that of the passage; band fluxes and rothalpy of the blade row of ADR 1531. What is not supported at such a pair gives a located error. Cases without such patches stay bit-identical. Limits fixed and committed before the first run; at least two planted faults caught by their own tests. Goldens: only edits that add entries. No existing test, golden, mutation patch or baseline_hashes is edited. Tests run hosted only.
