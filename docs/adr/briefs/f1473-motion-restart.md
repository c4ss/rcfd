# Brief: F-1473, a moving run does not continue silently from the file of a run without the motion (lead, 2026-12-27)

Branch: f1473-motion-restart
Items: F-1473
ADR: 1606
Rules version: 9
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 99000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> First show the fault with a hosted run: how far the continued run is from the uninterrupted one. Acceptance: every pair of motion in the run and motion in the file (none, dynamic mesh, frame with changing speed, sliding, overset) is either continued with equal bits, refused by name before anything changes, or taken over deliberately as a start from another state and said so in the report, never as exact; the way "start a moving run from a steady or resting result" must stay possible where it works today, so check first who uses it (examples, docs, tests, fan recipes); files and runs without motion keep every byte; a planted fault is caught. No edit of existing tests: list any that would need one. Limits registered before the runs, at most 2 hosted runs at once.

## Reading list

- docs/process/agent-rules.md 17000
- docs/adr/1601-f1455-registration-restart-files-for-runs-in-time-with-an-outlet-that-follows-the-flow.md 24000
- crates/rcfd-api/src/sim/restart.rs 58000
