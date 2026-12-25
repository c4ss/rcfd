# Brief: F-1373 (lead, 2026-12-24)

Branch: f1373-turning-wall-sound
Items: F-1373
ADR: 1464
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 138566

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's and holds the documents; it also read `crates/rcfd-fv/src/compressible.rs`, `crates/rcfd-mesh/src/gen.rs` and `crates/rcfd-fv/tests/msd_wall_turning_f1368.rs` in part.

## Goal

/goal The sound of a mass-spring-damper wall on a turning face, with the displacement of its plate, is compared with a closed form and with the same problem on a mesh at rest, and the error of row S of ADR 1452 is explained.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0243-f332-registration-mass-spring-damper-wall.md 43215
- docs/adr/0265-f341-registration-sponge-layer-on-moving-meshes.md 43876
- docs/adr/1432-f1354-registration-sponge-layer-and-spring-wall-of-a-case-on-a-moving-mesh.md 18933
- docs/adr/1452-f1368-registration-spring-wall-on-a-turning-face-and-under-oblique-waves-on-a-moving-mesh.md 15223

## Task

> Next item: your follow-up F-1373, ADR 1464: "Sound of a spring wall on a turning face against a reference", acceptance as in docs/roadmap/proposals/1452-F-1368.json. Look there as well into why row S had about twice its estimated error. New branch f1373-turning-wall-sound in a new worktree from lead-batch20-1223 (a4e7038bb or later).
> Same rules: brief and registration committed alone first, reading list under 194023 bytes; clean-room; no edit of an existing test, golden or mutation patch; every *.mutation.patch checked with --check at the end; at least two mutations; proposal JSON; hand-back with tip and what is not proven. For existing tests register "no failure that the base does not have", so that a known red of the base does not decide your status.
> At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.
