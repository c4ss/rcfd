# Brief: F-1368 (lead, 2026-12-24)

Branch: f1368-spring-wall-turning-face
Items: F-1368
ADR: 1452
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 152455

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's and holds the documents; it also read parts of `crates/rcfd-fv/src/compressible.rs`, `crates/rcfd-fv/src/compressible_bc.rs`, `crates/rcfd-api/src/rules.rs`, `crates/rcfd-api/src/dynmesh.rs`, `crates/rcfd-api/src/sponge_opts.rs` and `crates/rcfd-api/tests/acoustic_boundary_keys_f330.rs`.

## Goal

/goal The mass-spring-damper wall on a turning face is checked against a closed form with the centrifugal term built, its oblique reflection on a mesh that moves with the gas is compared with the run at rest, and it is decided whether a matched sponge on a rotating mesh gives a warning.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0243-f332-registration-mass-spring-damper-wall.md 43215
- docs/adr/0344-f407-registration-matched-sponge-moving-along-the-layer-and-rotating.md 49404
- docs/adr/1429-f330-registration-case-keys-of-the-impedance-boundary-sponge-and-spring-wall.md 23584
- docs/adr/1432-f1354-registration-sponge-layer-and-spring-wall-of-a-case-on-a-moving-mesh.md 18933

## Task

> Next item: your follow-up F-1368, ADR 1452: "Spring wall on a turning face and under oblique waves on a moving mesh", acceptance as in docs/roadmap/proposals/1432-F-1354.json. New branch f1368-spring-wall-turning-face in a new worktree from lead-batch20-1223 (de68088c0 or later).
> Same rules: brief and registration committed alone first, reading list under 194023 bytes; clean-room; no edit of an existing test, golden or mutation patch; a case without the keys keeps hash, text and results; every *.mutation.patch checked with --check at the end; at least two mutations; proposal JSON; hand-back with tip and what is not proven.
> Also decide there whether sponge_frame on a rotating mesh, which the docs call unmatched, should give a warning; if yes, build it as an additive one. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.
