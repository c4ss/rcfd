# Brief: F-1668, a memory limit for a solid run (lead, 2026-12-31)

Branch: f1668-memory-limit
Items: F-1668
ADR: 1750
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 120142

The lead gave this work as a message; the agent filed it here.

## Goal

A memory limit for `rcfd solid`, and for `rcfd run` if it is the same code: `--max-memory`, also as a key for the runner and the project tools if they have none.

- Before the solve: refuse if the estimate is above the limit, with both numbers.
- During the run: end by itself, with a clear message and an exit code of its own, before the limit is passed, on Windows and Linux.
- The work together with F-1661 is named and not built. Registration first.

## Reading list

- crates/rcfd-runner/src/sys.rs 31286
- crates/rcfd-runner/src/records.rs 6895
- crates/rcfd-runner/src/store.rs 18438
- crates/rcfd-cli/src/cmd_solid.rs 11958
- crates/rcfd-workspace/src/solid_run.rs 19948
- crates/rcfd-api/src/solid_case/cost.rs 31617
