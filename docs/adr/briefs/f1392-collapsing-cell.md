# Brief: F-1392 (lead, 2026-12-24)

Branch: f1392-collapsing-cell
Items: F-1392
ADR: 1498
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 71403

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A collapsing cell no longer alternates between its bound and evaporation in the cavitation coupling.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- docs/adr/1493-f1387-registration-stall-of-the-cavitation-coupling.md 17470
- crates/rcfd-fv/src/cavitation.rs 3633

In part: `CavIter` in `crates/rcfd-fv/src/vof.rs`, `crates/rcfd-fv/tests/cavitation_stall_f1387.rs`, `crates/rcfd-fv/tests/cavitating_venturi.rs`.

## Task

F-1392, ADR 1498, branch f1392-collapsing-cell: the follow-up on the cell that flips between its lower bound and free evaporation (steps 5 and 15 of 20), acceptance as in ADR 1493's proposal; at its end one recommendation on the defaults of both opt-ins together, for the maintainer. Rules as before: brief and registration alone first, one thing switched at a time, defaults keep their bits, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked, at least two mutations, proposal JSON, hand-back with tip and what is not proven. The machine is at about 90 %: 1 build job, 2 test threads. No push to main.

The acceptance: On ADR 1493's wedge venturi without AMG and with cavitation_band_law on, every corrector of the first 20 steps ends at or below 1e-9 in fewer than 60 re-linearisations, those of steps 5 and 15 included, where one cell alternates between its lower bound and evaporation now; the known miss N5 of ADR 0056 is run again and its worst step recorded against 1e-6; it is an opt-in with the defaults bit-identical; every limit not stated here is registered in the ADR before the run.
