# Brief: F-1326, the cycle of the small 120 mm fan (lead, 2026-12-23)

Branch: f1326-fan-cycle
Items: F-1326
ADR: 1402
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 6; 0; 64891

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1381-f1312-registration-first-flow-of-the-computer-fan.md 25898
- crates/rcfd-api/tests/first_fan_flow_f1312.rs 24652

## Task (the lead's message)

F-1326, "The cycle of the small 120 mm fan: outlet or blade", ADR 1402. Acceptance (follow-up in docs/roadmap/proposals/1381-F-1312.json): ComputerFan::rom_reference() at the design point of ADR 1381 on mesh C, one change per run: the outlet as radial_equilibrium_outlet; the outlet twice as far away. For each run whether it settles by the criterion of ADR 1381, the range of torque and static rise and the backflow at the outlet, and by that whether the cycle belongs to the outlet; if it does not, a transient run with a mean over time is proposed with its cost.
Read ADR 1381 (F-1312) and ADR 1397 (F-1324, on its own branch f1324-fan-convection-scheme): F-1324 tests sharper schemes on the default fan. Register a third and a fourth single change: tvd_minmod instead of upwind, and the wall treatment ADR 1381 did not use; and a control that repeats the cycling base run. Say from the fields where the cycle sits (hub corner, tip, wake, outlet) by the cells with the largest swing, and compare its period in iterations between the runs. Harness: reuse ADR 1381's test file by a new file, do not edit it.
All flow runs hosted, at most three jobs at a time (F-1324 holds four), gate branch deleted afterwards. The local pause holds until the lead writes "resume": brief, registration and harness text can be written now; local builds after it with 2 jobs, 2 threads. Hand back while the hosted runs go, with the run number.
Base lead-batch19-1223, new branch f1326-fan-cycle.

## Goal

/goal ADR 1402 with addendum 1 and the proposal file are committed on f1326-fan-cycle, and every registered run has its verdict.
