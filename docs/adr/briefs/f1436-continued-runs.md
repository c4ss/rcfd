# Brief: F-1436, a continued run has the bits of the uninterrupted one (lead, 2026-12-26)

Branch: f1436-continued-runs
Items: F-1436
ADR: 1600
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 74774

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

The acceptance of F-1436. From the lead's message, point 15 of the list of answers of 2026-12-26 (ADR 1553 question 1, answer (a)): continued runs may change
bits for the wall function `non_equilibrium` and for `outflow` with turbulence or rheology, so that they equal the uninterrupted run; uninterrupted runs keep
every bit; older files for `outflow` continue as now, with a warning. On its own branch and pull request.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1553-f1317-registration-the-boundary-pressure-right-after-a-restart.md 12606
- crates/rcfd-api/src/sim/restart.rs 47126
