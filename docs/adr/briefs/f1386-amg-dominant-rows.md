# Brief: F-1386 (lead, 2026-12-24)

Branch: f1386-amg-dominant-rows
Items: F-1386
ADR: 1492
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 62582

The lead gave this work in a message, summed up here by the agent. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

The pressure hierarchy leaves out cells whose diagonal outweighs their connections, so that step 2 of ADR 1482's wedge venturi costs no more with AMG than about twice what it costs without.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1482-f1227-registration-cost-of-the-cavitation-re-linearisations.md 22325
- docs/adr/1473-f1185-registration-parallel-kernels-with-the-bits-of-one-thread.md 21240

In part: `crates/rcfd-linalg/src/amg.rs`, `crates/rcfd-linalg/src/backend.rs` 60 to 95, `crates/rcfd-fv/src/pressure.rs` 495 to 700, `crates/rcfd-fv/tests/cavitation_cost_f1227.rs`.

## Task

- F-1386, ADR 1492, follow-up of F-1227 (ADR 1482). The acceptance in `docs/roadmap/proposals/1482-F-1227.json` is taken as written: "On ADR 1482's wedge venturi with amg_pressure = true, step 2 takes at most twice the time of the same step with amg_pressure = false, both on the same hosted runner, and the stored entries of all levels together are at most 3 times those of the first level; the pressure agrees with the run without AMG to a relative 1e-8; it is an opt-in, or every default result keeps its bits (baseline_hashes unedited); every limit not stated here is registered in the ADR before the run."
- The tiled sweeps of F-1185 and the equal bits over thread counts hold with the option too.
- F-1393 (branch `f1393-vof-amg-key`) and F-1392 are at work in the VOF part: their files are not changed.
- Brief and registration alone first, limits before runs, a wrong guess stays on record, no edit of an existing test, golden or mutation patch, all patches checked, at least two mutations, a build folder per source tree, proposal JSON, hand-back with tip and what is not proven.
- New branch and worktree from lead-batch20-1223 after the merge of F-1185. 1 build job and 2 test threads on this machine; times on hosted runners, at most 2 jobs at a time. No push to main.
