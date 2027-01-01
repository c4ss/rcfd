# Brief: F-1699, a contact node beyond the outline carries the part of its faces that lies opposite (lead, 2026-12-31)

Branch: f1699-contact-outline
Items: F-1699
ADR: 1784
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 91000

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> A node of the first surface that lies beyond the outline of the other one bears nothing, though up to half of its area may lie opposite, and the row beside it shows too much. Judge by a stiff block that hangs over an elastic one by any part of a cell. Register the weighted gap over the covered part, with the reason why the first way fails. Into the first registration: friction, faces that are no parallelograms, the cost and a mark in the `.vtu`. An area that goes to almost nothing must not give a stiffness that spoils the solve, nor a pressure that is a force over a tiny area. A part of `sliding = "small"` if it reaches main before a release, else a key of its own.

## Reading list

- crates/rcfd-fem/src/contact.rs 60000
- crates/rcfd-fem/src/contact/friction.rs 7500
- crates/rcfd-api/src/solid_case/fits.rs 3500
- crates/rcfd-api/src/solid_case/bodies.rs 20000

## Task

As the goal says. The checks and their limits are registered in the ADR before a hosted run.
