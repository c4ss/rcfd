# Brief: F-1763, a loose body that slides far ends the run (lead, 2027-01-01)

Branch: f1763-loose-body
Items: F-1763
ADR: 1819
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 44000

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> A frictionless body that nothing holds and that slides many cells ends the run with the reason and the remedy: friction, a small load, or holding one point. Register when it counts as loose, so that a ring pushed on purpose over many cells is not stopped. F-1744 goes to users only together with it.

## Reading list

- crates/rcfd-fem/src/contact/fields.rs 6000
- crates/rcfd-fem/src/contact/approach.rs 8000
- crates/rcfd-fem/src/contact/friction.rs 14000
- crates/rcfd-api/src/solid_case/bodies.rs 16000

## Task

As the goal says. The checks and their limits are registered in the ADR before a hosted run.
