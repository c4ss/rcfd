# Brief: F-1744, friction on a round surface of irregular faces holds what it should (lead, 2026-12-31)

Branch: f1744-mean-normal
Items: F-1744
ADR: 1800
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 129000

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> Friction on facets that lean against the surface they stand for holds too much. See first how much of it F-1699 takes away, then use a mean normal for the direction of friction and pressure. Judge by the two rings pushed along the axis: 1.1 times the friction must slip at 12 irregular cells, and the force after 50 µm stays within a limit that is registered. A mean normal must not go over a sharp edge inside a surface; the angle is registered, and the record says what happens at a real edge. A solve that stops without an end must say that friction may not hold. Judge the normals by how much they lean first, then by 12, 24 and 48 cells.

## Reading list

- crates/rcfd-fem/src/contact.rs 60000
- crates/rcfd-fem/src/contact/covered.rs 18000
- crates/rcfd-fem/src/contact/friction.rs 30000
- crates/rcfd-fem/src/shell3_curvature.rs 9000
- docs/adr/1784-f1699-registration-a-contact-node-beyond-the-outline-carries-what-lies-opposite.md 12000

## Task

As the goal says. The checks and their limits are registered in the ADR before a hosted run.
