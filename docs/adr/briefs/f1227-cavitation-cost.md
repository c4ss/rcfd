# Brief: F-1227 (lead, 2026-12-24)

Branch: f1227-cavitation-cost
Items: F-1227
ADR: 1482
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 141776

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

The cost of a pressure re-linearisation on the wedge venturi is split into solver set-up, iterations and source evaluation by an opt-in print, and the part that makes step 2 slow is located with its numbers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1193-f127-registration-wedge-diagnosis.md 35056
- docs/adr/1196-f127-registration-per-component-rau.md 37227
- docs/adr/1462-f1225-registration-one-pressure-matrix-per-step-with-periodic-faces.md 14852
- crates/rcfd-fv/src/cavitation.rs 3633
- crates/rcfd-linalg/src/amg.rs 31991

In part, by lines, about 45 KB together: `crates/rcfd-fv/src/vof.rs` 785 to 960, 1272 to 1290 and 1665 to 1960; `crates/rcfd-fv/src/pressure.rs` 1 to 112 and 384 to 630; `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs` 1 to 75 and 440 to 531.

## Task

F-1227, ADR 1482, "Diagnosis of the cost of the cavitation pressure re-linearisations on the wedge venturi"; acceptance in docs/roadmap.json. Read the whole entry, its notes and its dependencies, and say which open points of partial dependencies touch this item. New in batch 20: F-1225 (ADR 1462) keeps the pressure matrix and hierarchy when every input has the same bits, F-1376 (ADR 1467) makes the hierarchy build cheaper; measure on the present batch, not on old numbers. F-1185 (branch f1185-parallel-kernels) is changing the same kernels: do not edit rcfd-linalg. Brief and registration committed alone first, every limit registered before its run, reading list under 194023 bytes; clean-room; any repair keeps the bits of the defaults or is opt-in; no edit of an existing test, golden or mutation patch (additive inventory rows allowed); all mutation patches checked with `--check` at the end; at least two mutations; no failure that the base does not have; proposal JSON; hand-back with tip, what is not proven and questions with a recommendation. New branch f1227-cavitation-cost in a new worktree from lead-batch20-1223, own CARGO_TARGET_DIR, at most 2 build jobs and 2 test threads, one cargo command at a time; timing on hosted runners, base and branch in turns. No other push.

The acceptance in docs/roadmap.json: Every limit not stated here is registered in the ADR before the run. On ADR 1192's venturi (6900 cells, sigma 0.40), the wall time of each pressure re-linearisation of a step is split into the linear-solver set-up, its iterations and the source evaluation, printed through an opt-in with the defaults bit-identical, and the part that makes step 2 cost 310 s (180 re-linearisations at about 1.7 s each, against 9 ms each at step 1, ADR 1193 row C3c) is located with its numbers.
