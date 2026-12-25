# Brief: F-1356, the exchange between fan passage and room comes to rest (lead, 2026-12-23)

Branch: f1356-fan-room-exchange
Items: F-1356
ADR: 1435
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 12; 0; 85168

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1413-f1339-registration-the-outlet-for-a-fan-that-blows-into-a-free-room.md 25857
- docs/roadmap/proposals/1413-F-1339.json 2373
- crates/rcfd-api/tests/fan_free_room_f1339.rs 42597

## Task (the lead's message)

> Then F-1356, ADR 1435 (acceptance: follow-up fan-room-exchange-at-rest in docs/roadmap/proposals/1413-F-1339.json), new branch f1356-fan-room-exchange in a new worktree from lead-batch20-1223. Register the relaxation, the stop rule and the limits (1 percent of 32.64 Pa and of the torque) before any run, start from the last state of F-1339, and name beforehand the largest number of rounds. Hosted runs on your own gate branch are fine, at most 2 fan jobs at a time (F-1344 holds the others); delete the branch at the end. Locally at most 2 build jobs and 2 test threads, one cargo command at a time. Same rules as before; push nothing else.

The acceptance named there:

> Every limit not stated here is registered in the ADR before the run. The two domains of ADR 1413 (passage of ComputerFan::rom_reference() on mesh C, room at rest) exchange profiles until static rise into the room and torque change by at most 1 percent between two rounds (of the scale 32.64 Pa, of the torque), with a relaxation registered beforehand and starting from the last state of ADR 1413. The means that are exchanged leave out the start of a run that converges early. The factors that restore volume flow and angular momentum lie within 0.98 to 1.02, also where air flows back through the plane. The static rise into the room is given with the change of the last round and with the change that a finer room makes at the same profile. The page on fan flow gets the result. If the exchange does not come to rest, it is said whether the room or the passage causes it. No validation: no measured data of this fan exist.

"Same rules as before" are those of F-1350: registration committed alone first; clean room; no edit of an existing test, golden or mutation patch; mutations; proposal file; a hand-back with the tip and what is not proven.

## Goal

/goal ADR 1435 with its addendum and the proposal file are committed on f1356-fan-room-exchange, and every registered run has its verdict.
