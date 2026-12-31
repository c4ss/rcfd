# Brief: F-1681, a contact solve gets out of a circle of its closed points (lead, 2026-12-31)

Branch: f1681-contact-circle
Items: F-1681
ADR: 1765
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 66034

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> A contact solve that gets out of such a circle by itself, proven on general cases. A solve that converges today keeps every byte; the damped way starts only when a circle is found, is named in the report and the log, and ends in the same state as the undamped one where both exist. First the message, by itself.

## Reading list

- crates/rcfd-fem/src/contact/friction.rs 44250
- crates/rcfd-fem/src/contact/watch.rs 4540
- crates/rcfd-fem/src/contact/keep.rs 17244

## Task

As the goal says. The checks and their limits are registered in the ADR before the code.
