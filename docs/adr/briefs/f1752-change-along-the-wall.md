# Brief: F-1752, the change of the velocity along a wall (lead, 2026-12-31)

Branch: f1752-change-along-the-wall
Items: F-1752
ADR: 1808
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 66559

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1808](../1808-f1752-registration-the-change-of-the-velocity-along-a-wall.md).

## Goal

One key, off by default and then bit for bit as today, that takes the change of the velocity along a wall from the wall itself, so that a friction law gives the right force on tetrahedra.

## Reading list

- crates/rcfd-fv/src/wall_offset.rs 7881
- crates/rcfd-fv/src/diffusion.rs 17880
- crates/rcfd-turb/src/sst.rs 40798

## Task

Limits before the code. A planted fault that a named test catches. Documentation of the key or the hint. What does not fit is reported as it is.
