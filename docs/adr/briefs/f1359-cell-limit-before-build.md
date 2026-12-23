# Brief: F-1359 (lead, 2026-12-23)

Branch: f1359-cell-limit-before-build
Items: F-1359
ADR: 1439
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 180574

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal The server process judges the cell limit by the estimate before a mesh is built, in design_run_study, design_evaluate, design_run_operating_map and session.initialize, and every case below the limit gives equal bytes.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0844-f989-registration-case-facts-estimate-for-mesh-files.md 32850
- docs/adr/0189-adr-0173-amendment-5-f274-registration-design-study-evaluations-on-the-runner.md 36958
- docs/adr/1371-f1292-registration-the-design-loop-varies-a-build-parameter.md 22031
- crates/rcfd-api/src/mesh_preview.rs 31509
- crates/rcfd-api/src/design/case_eval.rs 17706
- crates/rcfd-api/src/design/meshes.rs 9352
- crates/rcfd-api/src/built.rs 4435
- crates/rcfd-api/tests/case_facts_estimate_adr0812.rs 11392

## Task

> Next item: F-1359, ADR 1439, with the acceptance of your addendum. New branch f1359-cell-limit-before-build in a new worktree from lead-batch20-1223 (b69b25816 or later), NOT on top of f702 (that waits for the maintainer). Same rules: brief and registration committed alone first, with a reading list under 194023 bytes; clean-room; no edit of an existing test, golden or mutation patch; cases below the limit bit-identical; mutations; proposal JSON; hand-back with tip and what is not proven. Prove the refusal by the estimate alone: no test, control or mutation may build a big mesh; the memory shortage of today must not come back (for a mutation that takes the limit away, use a case just above a small max_cells). At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.
