# Brief: F-1417 (lead, 2026-12-24)

Branch: f1417-volume-balance
Items: F-1417
ADR: 1526
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 85612

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

It is known why the volume balance of a cavitating run is off by up to 1.5e-3 in steps whose coupling is closed, and check N5 of ADR 0056 is met or the reason why it cannot be is shown.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- docs/adr/1493-f1387-registration-stall-of-the-cavitation-coupling.md 17470
- docs/adr/1498-f1392-registration-collapsing-cell-in-the-cavitation-coupling.md 17842

In part: `CavIter` in `crates/rcfd-fv/src/vof.rs`.

## Task

F-1417, ADR 1526: why the volume balance reaches 9e-4 in runs whose coupling is closed. The agent writes the acceptance in the registration, limits before any run. A pull request of its own. Tests run hosted, at most one job at a time. No edit of an existing test, golden or mutation patch.
