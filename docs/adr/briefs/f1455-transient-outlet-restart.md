# Brief: F-1455, restart files for runs in time with an outlet that follows the flow (lead, 2026-12-26)

Branch: f1455-transient-outlet-restart
Items: F-1455
ADR: 1601
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 138884

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

The acceptance of F-1455, at most 8 job hours. From the lead's messages: look first at F-1446, which holds the outlet pressure of the iteration before in the
steady solver, and at F-1436 (ADR 1600), whose agent works on the same files; agree with that agent who touches what. The registration may be written at once;
code only when the interface of F-1436 is final, on a branch from it.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1600-f1436-registration-continued-runs-with-the-bits-of-the-uninterrupted-one.md 5451
- docs/adr/1553-f1317-registration-the-boundary-pressure-right-after-a-restart.md 12606
- crates/rcfd-api/src/sim/restart.rs 48611
- crates/rcfd-api/src/bc_cat.rs 42972
- crates/rcfd-api/tests/f1317/mod.rs 14202
