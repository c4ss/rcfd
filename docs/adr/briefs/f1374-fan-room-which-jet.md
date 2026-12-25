# Brief: F-1374, which jet leaves the fan, free or along the wall (lead, 2026-12-24)

Branch: f1374-fan-room-which-jet
Items: F-1374
ADR: 1465
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 30; 0; 81287

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md 18909
- docs/roadmap/proposals/1435-F-1356.json 2128
- crates/rcfd-api/tests/fan_room_exchange_f1356.rs 45909

## Task (the lead's message)

> Next item: your follow-up fan-room-which-jet, now F-1374, ADR 1465 (acceptance in docs/roadmap/proposals/1435-F-1356.json; every other limit registered before the run). What the maintainer needs to know in the end: for a 120 mm fan that blows into free air, which static rise to use, and by how much it can be off because of the two flows. So the item should show (a) whether an unsteady room run started from still air, with the fan's profile switched on, stays with the wall jet or goes over to the free jet, and the same from the free jet with a disturbance; (b) whether the distance of the room's walls and of the wall around the fan (a fan in a plate against a fan standing free) decides it; (c) the static rise with the wall jet with the exchange brought to rest, by the same rule as F-1356. Turbulence model, swirl and size of the room as in ADR 1435, changed one at a time. Literature on swirling jets and the Coanda effect may be read and cited from open sources, clean-room as always; no numbers from memory. If (a) needs more than about 12 hours of hosted time per run, stop at the registration and tell me the cost. New branch f1374-fan-room-which-jet in a new worktree from lead-batch20-1223; hosted runs on your own gate branch, at most 2 fan jobs at a time beside F-1351's; delete the branch afterwards. Rules as before; hand-back with tip, a table and what is not proven.

The acceptance:

> Every limit not stated here is registered in the ADR before the run. The room of ADR 1435 with its last profile has two steady flows, a free jet and a jet along the wall. Unsteady runs of the slice start from each of the two and from rest and run until the pressure behind the fan stands still or repeats; it is said which flow each one ends in. The profile is varied in swirl by plus and minus 10 percent to say how near the change from one flow to the other is. If the jet along the wall lasts, the exchange with the passage is brought to rest in it with the rules of ADR 1435 and its static rise into the room is given beside the 18.7 Pa of the free jet. It is said what a slice about the axis cannot show of a real jet. The page on fan flow gets the result. No validation: no measured data of this fan exist.

## Goal

/goal ADR 1465 with its addendum and the proposal file are committed on f1374-fan-room-which-jet, and every registered run has its verdict.
