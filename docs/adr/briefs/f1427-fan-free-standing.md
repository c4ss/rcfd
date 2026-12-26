# Brief: F-1427, the static rise of a fan that stands free, brought to rest in time (lead, 2026-12-25)

Branch: f1427-fan-free-standing
Items: F-1427
ADR: 1548
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 20; 0; 106913

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md 18909
- docs/adr/1465-f1374-registration-which-jet-leaves-the-fan-free-or-along-the-wall.md 21105
- crates/rcfd-api/tests/fan_room_jets_f1374.rs 51857

## Task (the lead's message)

> F-1374 is in main (PR 1336, recorded as partial). Very useful result. Please continue with its follow-up F-1427, "Bring the static rise of a free-standing fan to rest, in time" (in docs/roadmap.json on main; its acceptance is binding).
>
> 1. ADR 1548, new worktree and branch f1427-fan-free-standing from origin/main. Register limits, run list and expected machine hours before the first run.
> 2. Budget: up to 50 machine hours, at most 2 jobs at a time (3 if the queue is empty). Think first about what makes the J2 difference (time step 2.3 Pa, scheme 2.9 Pa), so that the runs decide between causes and do not only repeat. If a cheaper design answers the acceptance, take it. Above the budget, ask me.
> 3. Save restart files so that a run cut by its time limit goes on.
> 4. Rules as before: runs and tests only on hosted machines, no existing test, golden or planted fault edited, no default changed, no trailers, docs/roadmap.json is mine.
> Report as last time: first what a designer can take from it, then limits and misses.

The acceptance:

> Every limit not stated here is registered in the ADR before the run. The free jet of ADR 1465 behind the small 120 mm fan has a pressure in its core that differs by 2.3 Pa with half the time step and by 2.9 Pa with linear_upwind. The fan that stands free (rest/body of ADR 1465) runs with three time steps, each a factor of two apart, until the pressure behind the fan stands still or repeats, and it is said whether the difference stays or was a start-up that had not ended. The same is done with a second-order scheme for convection. The exchange with the passage is then brought to rest for the fan that stands free by the rules of ADR 1435, with the time means of the room, and its static rise is given beside the 18.7 Pa of ADR 1435 and the 20.3 Pa of one round, with the part of the difference that comes from runs in time in place of steady rooms. The page on fan flow gets one static rise for a fan that stands free and by how much it can be off. No validation: no measured data of this fan exist.

## Goal

/goal F-1427 is met clause by clause in a draft pull request with green hosted checks, or each miss is recorded with its number.
