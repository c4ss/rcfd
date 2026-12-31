# Brief: F-1491, the coupled solver weighs the continuity rows like the momentum rows (lead, 2026-12-27)

Branch: f1491-row-units
Items: F-1491
ADR: 1620
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 80000

The lead gave this work as messages; the agent filed them here. The reading list is the agent's.

## Goal

> The item with the unit of the continuity rows is F-1491 (ADR 1620), as an opt-in key with default bits unchanged; a default would be the maintainer's decision, later. Its cases are the 149 and the 84 as a regression plus new ones that decide.

> Registration first, then code, no push and no hosted run. 14 of 24 boxes that blow up at the default linear tolerance is the more serious fault of the two for users: find the cause before a remedy, and if the remedy would change a default, stop and tell me with numbers.

## Reading list

- crates/rcfd-fv/src/coupled.rs 60000
- crates/rcfd-linalg/src/solvers.rs 20000
