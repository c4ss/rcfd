# Brief: F-1428, the cells beside the inlet of the packed bed (lead, 2026-12-26)

Branch: f1428-porous-inlet
Items: F-1428
ADR: 1572
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 111000

The lead gave this work as a message, not as a file; the agent filed it here afterwards. The reading list is the agent's.

## Goal

/goal It is known, with a number from a case with an exact answer, whether the velocity in the cells beside the inlet of the packed bed is right; if it is a fault, the smallest case shows it and a repair is proposed, opt-in or with the list of what it moves.

## Reading list

- docs/process/agent-rules.md 15042
- crates/rcfd-fv/src/simple.rs 95958

## Task

> Work it out by hand first (continuity alone fixes the mean velocity in plug flow). 2 job hours. If nothing is wrong, a paragraph to the lead is enough and no pull request; if something is, tell the lead before changing code, so that an item can be entered.
