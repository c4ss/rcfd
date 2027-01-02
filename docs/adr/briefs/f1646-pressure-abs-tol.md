# Brief: F-1646, a run in time whose pressure solves end at `solver.pressure_abs_tol` (lead, 2026-12-28)

Branch: f1646-pressure-abs-tol
Items: F-1646
ADR: 1727
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 101788

The lead gave this work as a message; the agent filed it here. The reading list and its sum are the agent's.

## Goal

/goal F-1646: a run in time says when its pressure solves ended at `solver.pressure_abs_tol` before they met their relative tolerance and that matters (proposed in ADR 1725).

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/1725-f1644-registration-a-gas-run-in-time-with-a-loose-inner-tolerance-says-so.md 8573
- crates/rcfd-fv/src/pressure.rs 56602
- crates/rcfd-linalg/src/solvers.rs 15271

## Task

> F-1646, ADR 1727, small: a warning only, own branch on top of f1644, same places and manner as `loose_tolerance`; name how many solves ended at it and the relative residual they had; bits unchanged. A steady run ends at a small residual by itself: say why it is quiet there or not. Before the first hosted run compile with clippy here once 5 GB are free (-j 2, one thing at a time, check first, start in the next command).
