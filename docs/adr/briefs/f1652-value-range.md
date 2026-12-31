# Brief: F-1652, a run whose values explode but stay finite (lead, 2026-12-28)

Branch: f1652-value-range
Items: F-1652
ADR: 1733
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 73133

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

"A gas, free-surface or compressible run whose values explode but stay finite is ended as diverged": a guard like those the incompressible solvers have.

1. From general measures: speed against the largest that start, boundaries and speed of sound explain; mass error against the flow; density or temperature out of any sensible range.
2. Limits far from good runs, measured on the shipped cases and tests so that none of them is stopped.
3. If a default guard could change a run that ends well today, bits or end, make it a warning by default and say so.
4. The text of the variable-density solver's own message belongs to F-1649.

Base: the branch of F-1650.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1731-f1650-registration-a-run-that-diverged-never-ends-with-exit-code-0.md 7912
- crates/rcfd-api/src/turbulence_range.rs 10217
- crates/rcfd-api/src/runctl.rs 38491
