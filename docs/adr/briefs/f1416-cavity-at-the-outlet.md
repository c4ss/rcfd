# Brief: F-1416 (lead, 2026-12-24)

Branch: f1416-cavity-at-the-outlet
Items: F-1416
ADR: 1525
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 71775

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

It is known why the speed runs away in the last cells before the outlet once a cavity reaches it, and an opt-in ends it if the cause allows one.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0056-wave29b-mixture-cavitation.md 31283
- docs/adr/1498-f1392-registration-collapsing-cell-in-the-cavitation-coupling.md 17842
- crates/rcfd-fv/src/cavitation.rs 3633

In part: `crates/rcfd-fv/src/vof.rs` (the phase-fraction transport and `VofSolver::step`), `bc.rs`, `convection.rs`, `pressure.rs`.

## Task

F-1416, ADR 1525: why the speed runs away in the last cells before the outlet once the cavity reaches it in ADR 0056's venturi. First the cause, by a registered table of runs that change one thing at a time (outlet condition, backflow, time step, Courant number, density there), then a repair as an opt-in with the defaults bit-identical, if the cause allows one. The agent writes the acceptance in the registration, limits before any run. A pull request of its own, on top of f1392-collapsing-cell if it needs that code. Tests run hosted, at most one job at a time. No edit of an existing test, golden or mutation patch.
