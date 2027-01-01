# Brief: F-1758, a contact solve with metal that yields ends at the first try (lead, 2027-01-01)

Branch: f1758-search-with-yielding
Items: F-1758
ADR: 1814
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 112000

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> A press fit in a metal that yields goes round: the first try of each load step ends with the circle message, and in the first step of the hot stage the residual stays near 1 for dozens of iterations. Find out whether the same model settles elastic, what the second try does otherwise and whether the first can start so, whether a local cure is enough and what it costs when nothing yields, and a setting that helps today. Elastic cases stay bit for bit. The log says early that a second try lies ahead, and when it begins.

## Reading list

- crates/rcfd-fem/src/contact.rs 70000
- crates/rcfd-fem/src/contact/yielding.rs 9000
- crates/rcfd-fem/src/contact/friction.rs 9000
- docs/adr/1765-f1681-registration-a-contact-solve-that-goes-round-says-where-and-what-to-do.md 12000
- docs/adr/1794-f1738-registration-metal-that-yields-in-a-solid-case.md 12000

## Task

As the goal says. The checks and their limits are registered in the ADR before a hosted run.
