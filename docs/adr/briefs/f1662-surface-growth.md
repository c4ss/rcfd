# Brief: F-1662, a named surface of a solid moves until its stress is even (lead, 2026-12-31)

Branch: f1662-surface-growth
Items: F-1662
ADR: 1744
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 210000

The lead gave this work as a message; the agent filed it here.

## Goal

F-1662 as ADR 1738 scopes it. Of F-1573, which is not begun, only the common part: move the nodes of a named surface, the inner nodes follow smoothly, the cells are checked, faces stay. It is a piece of the library that F-1573 can use later.

- The case says which stress counts (von Mises or the safety against fatigue), the target, the rounds and the limits.
- Every round is saved, so that a stop loses at most one. A line for each round.
- The check of the ellipse is the core.
- Rounds, saving and report look like those of F-1663.

## Reading list

- docs/adr/1738-plan-what-a-design-loop-of-solid-parts-is-missing.md 16000
- crates/rcfd-fem/src/mesh.rs 45000
- crates/rcfd-mesh/src/shape_report.rs 25000
- crates/rcfd-api/src/solid_case.rs, the parts named in the ADR 80000
- crates/rcfd-api/src/solid_case/fatigue_states.rs 18000
- crates/rcfd-workspace/src/solid_run.rs 26000
