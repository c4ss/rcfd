# Brief: F-1354 (lead, 2026-12-24)

Branch: f1354-acoustic-keys-moving-mesh
Items: F-1354
ADR: 1432
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 174420

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's and holds the documents; it also read parts of `crates/rcfd-fv/src/compressible.rs`, `crates/rcfd-fv/src/compressible_bc.rs`, `crates/rcfd-api/src/comp.rs`, `crates/rcfd-api/src/dynmesh.rs` and `crates/rcfd-fv/tests/sponge_f341.rs`.

## Goal

/goal A case with [dynamic_mesh] selects the frame of its sponge layer, the moving-mesh tube check of ADR 0265 runs from a case file, and the mass-spring-damper wall is built on a moving mesh and checked, or stays a located error.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0243-f332-registration-mass-spring-damper-wall.md 43215
- docs/adr/0265-f341-registration-sponge-layer-on-moving-meshes.md 43876
- docs/adr/0344-f407-registration-matched-sponge-moving-along-the-layer-and-rotating.md 49404
- docs/adr/1429-f330-registration-case-keys-of-the-impedance-boundary-sponge-and-spring-wall.md 23584

## Task

> Next item: your follow-up F-1354, ADR 1432, sponge layer and spring wall of a case on a moving mesh (acceptance in docs/roadmap/proposals/1429-F-330.json). New branch f1354-acoustic-keys-moving-mesh in a new worktree from lead-batch20-1223.
> Same rules: brief and registration committed alone first, reading list under 194023 bytes; clean-room; no edit of an existing test, golden or mutation patch; a case without the new keys keeps hash, text and results; every *.mutation.patch in the repository checked with --check at the end; mutations; proposal JSON; hand-back with tip and what is not proven.
> If the spring wall cannot be built soundly on a moving mesh, the located error stays, as the acceptance allows. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.
