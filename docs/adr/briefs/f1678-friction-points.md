# Brief: F-1678, friction with symmetric_points converges (lead, 2026-12-31)

Branch: f1681-contact-circle
Items: F-1678
ADR: 1762
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 48790

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> The F-1615 case solves with the key in about as many iterations as without it, the press fit stays at 0.65 %, results without the key keep every byte, one planted fault.

## Reading list

- crates/rcfd-fem/src/contact/friction.rs 44250
- crates/rcfd-fem/src/contact/watch.rs 4540

## Task

As the goal says. The checks and their limits are registered in the ADR before the code.
