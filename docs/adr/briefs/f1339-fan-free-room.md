# Brief: F-1339, the outlet for a fan that blows into a free room (lead, 2026-12-23)

Branch: f1339-fan-free-room
Items: F-1339
ADR: 1413
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 13; 0; 75139

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md 16537
- docs/fan-flow.md 5425
- crates/rcfd-api/src/bc_cat.rs 38836

## Task (the lead's message)

> A new item, F-1339, ADR 1413: "The outlet for a fan that blows into a free room". The user's target is a 120 mm computer fan, which has no duct behind it, and your page names that gap. Acceptance: Every limit not stated here is registered in the ADR before the run. For ComputerFan::rom_reference() the static pressure rise, torque and backflow at the design point are given with (1) the short duct and radial equilibrium of F-1338, and (2) a downstream domain that opens into a room (larger radius behind the frame, entrainment boundary at the side, uniform room pressure far away), built with what the mesh generator can do today or with a named, small extension; the pressure rise is formed by the definition that a fan curve uses (static at the outlet minus total at the inlet) and compared between both; it is said which set-up a designer of a case fan should use, and how large the difference is. No validation, no measured data exist.
>
> First only the scoping: read what the generator, the interface pairs and the opening boundary can do; name the cheapest set-up that answers the question, cells, hours, risks, and what would have to be built; brief and registration alone, then stop and report to me before any code or run. Open published literature only, clean room: no vendor code or manuals. 2 jobs, 2 threads locally; the hosted machines are full, start nothing there now.

Base 11a70ef55 (lead-batch19-1223), new branch f1339-fan-free-room.

## Goal

/goal ADR 1413 with its addendum and the proposal file are committed on f1339-fan-free-room, and every registered run has its verdict.
