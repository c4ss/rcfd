# Brief: F-1413 (lead, 2026-12-24)

Branch: f1413-compressible-rotating-zone
Items: F-1413
ADR: 1531
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 155679

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal Finish F-1413 by its acceptance with ADR 1531: an opt-in rotating zone in the compressible solver with the absolute velocity as unknown, so that a turning blade row can stand before the compressible mixing plane.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1483-f1206-registration-compressible-mixing-plane-on-the-compressible-solver.md 18360
- docs/adr/1108-f126-registration-compressible-mixed-out-state-rothalpy-and-downstream-velocity.md 31525
- docs/adr/0008-mrf.md 17104
- crates/rcfd-fv/src/sources.rs 13114
- crates/rcfd-api/src/comp.rs 28904
- crates/rcfd-api/src/mixing_run.rs 29353

The agent also read parts of `crates/rcfd-fv/src/compressible.rs`, `crates/rcfd-api/src/sources.rs`, `crates/rcfd-api/src/sim.rs` and `crates/rcfd-api/src/features.rs`.

## Task

> Finish roadmap item F-1413 by its acceptance, with ADR 1531, and hand back a draft pull request. Keys, names and refusals match those of the incompressible MRF zone. Registration first, with every limit, the runs and the decision rule, before any result. No test or run on the shared machine; tests run hosted. No existing test, golden, mutation patch or baseline_hashes.rs is edited; a case without the zone stays bit-identical. What the zone cannot be combined with is refused at its case key with a reason. At least one committed mutation patch that the new test catches.
