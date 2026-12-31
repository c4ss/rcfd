# Brief: F-1647, a floor of the linear solves that scales with the flow (lead, 2026-12-28)

Branch: f1647-pressure-floor-of-flow
Items: F-1647
ADR: 1728
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 106164

The lead gave this work as a message; the agent filed it here. The reading list and its sum are the agent's.

## Goal

/goal F-1647: an opt-in floor of the pressure solves that scales with the flow, so that small slow flows are solved as their large likeness is (proposed in ADR 1727).

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/1727-f1646-registration-a-run-in-time-says-when-pressure-abs-tol-ended-its-pressure-solves.md 6883
- crates/rcfd-api/src/pressure_floor.rs 4924
- crates/rcfd-fv/src/pressure.rs 57744
- crates/rcfd-linalg/src/solvers.rs 15271

## Task

> F-1647, ADR 1728: the built-in pressure floor of 1e-14 is too coarse for small slow flows (1.6 % in 0.1 mm, 35 % in 0.01 mm at 1 mm/s). As an opt-in key (for example a value of solver.pressure_abs_tol that scales with the flow: a fraction of the through-flow you already compute for F-1646), default bit-identical; the notice then names it as the way out. Steady runs too: with it `simplec` must reach its tolerances in the small boxes; a steady run that ends as not_converged because of the floor names the floor as the cause. Checks: your boxes at 1, 0.1 and 0.01 mm against the same flow scaled to 1 m by the Reynolds number (exact similarity: that is the reference). Branch on top of f1646, one small hosted run.
