# Brief: F-1317, the boundary pressure right after a restart (lead, 2026-12-25)

Branch: restart-outlet-pressure
Items: F-1317
ADR: 1553
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 140983

The lead gave this work as a message, not as a file; the agent filed it here afterwards. The reading list is the agent's.

## Goal

/goal It is shown with evidence whether this is a defect a user can meet; if it is, a small draft pull request repairs it with defaults bit-identical and green hosted checks; if it is not, it is written down why.

## Reading list

- docs/process/agent-rules.md 15042
- crates/rcfd-api/src/sim/restart.rs 46156
- crates/rcfd-api/src/bc_cat.rs 38836
- docs/adr/1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md 40949

## Task

> Finding of the F-1394 agent: right after a restart, before the first iteration, `boundary_field("p")` does not return the outlet pressure stored in the file. Read the code: what the file stores, what is rebuilt, which outlets are touched, who reads the value before the first iteration, and whether a restarted run differs from an uninterrupted one. If it is a defect: registered before the repair, a test that fails without it, one planted fault, no bit of a run or of a restarted run changed. If the repair would change bits of a restarted run by default, report the choice.
