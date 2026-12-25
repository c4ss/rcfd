# Brief: F-1387 (lead, 2026-12-24)

Branch: f1387-cavitation-coupling-stall
Items: F-1387
ADR: 1493
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 76258

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

The reason why each corrector of the cavitation coupling ends at its cap of 60 on the wedge venturi is shown, by switching one thing at a time.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- docs/adr/1482-f1227-registration-cost-of-the-cavitation-re-linearisations.md 22325
- crates/rcfd-fv/src/cavitation.rs 3633

In part: `crates/rcfd-fv/src/vof.rs`, `CavIter` and its use in `VofSolver::step`; the notes of F-127, F-1226, F-1227 and F-1228 in docs/roadmap.json.

## Task

F-1387, ADR 1493: "Why the cavitation coupling stops at its cap on the wedge venturi", with the acceptance of ADR 1482's proposal as written. Use `amg_pressure = false`, so that a step takes about a second. Read the notes of F-127 and of the items it names first; the wedge's symmetry-plane error (F-1226) and F-1228 (branch f1228-wedge-density, still at work) are neighbours: do not change their files, say if the cause leads there. Brief and registration alone first; the cause shown by switching one thing at a time; a guess that turns out wrong stays on record; repairs opt-in, defaults keep their bits; no edit of an existing test, golden or mutation patch; a miss stays on record; all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch in a new worktree from lead-batch20-1223. 1 build job, 2 test threads. No push to main.

Also, from the answer to ADR 1482 question 1: put the advice on `amg_pressure = false` for cavitating venturi runs where the cavitation settings are documented, with the numbers.

The acceptance: On ADR 1482's wedge venturi, step 2, the cells that hold the difference between the linearised and the exact source at 2.6e-7 are named with their pressure, source and bounds, and the cause is shown by a run in which each corrector ends below the tolerance of 1e-9 in fewer than 60 re-linearisations, or by a proof that the present linearisation cannot; the defaults keep their bits; every limit not stated here is registered in the ADR before the run.
