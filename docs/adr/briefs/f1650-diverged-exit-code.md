# Brief: F-1650, a run that diverged can end with exit code 0 (lead, 2026-12-28)

Branch: f1650-diverged-exit-code
Items: F-1650
ADR: 1731
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 116376

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

A variable-density run that diverged finished with exit code 0. A caller, such as a design loop, then takes the run for good. `rcfd run` has 5 for a run that ended without meeting its tolerances and 6 for one that diverged.

1. Find the way it slips through: variable density in time and steady, compressible and low Mach; also what the runner, the finish event and the run state of the MCP tools say.
2. Repair it at the root, for every solver.
3. Tests with a planted fault. Existing tests are not edited; one that expects 0 for such a run is named.

Base: origin/main if the fault is there.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1436-f1357-registration-the-service-reports-a-diverged-run-as-diverged.md 11898
- docs/adr/1437-f1358-registration-a-non-finite-flow-in-a-coupled-step-ends-as-diverged.md 9632
- crates/rcfd-api/src/runctl.rs 37927
- crates/rcfd-api/src/service.rs 40406

Of `service.rs` only the ends of a run were read; the size is that of the part.
