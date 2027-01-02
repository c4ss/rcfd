# Brief: F-1861, heat and friction in wall cells of inner corners (lead, 2027-01-02)

Branch: f1861-inner-corner-walls
Items: F-1861
ADR: 1917
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 54000

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1917](../1917-f1861-registration-heat-and-friction-in-wall-cells-of-inner-corners.md).

## Goal

It is known whether the wall heat of leaning wall cells in an inner corner is wrong, by how much, and which of the existing keys helps.

## Reading list

- crates/rcfd-fv/src/diffusion.rs 20000
- crates/rcfd-fv/src/wall_offset.rs 4000
- crates/rcfd-fv/src/gradient.rs 30000

## Task

Register a corner case with an exact heat and the three values of `solver.gradient_boundary` side by side, with a flat wall of uneven temperature as the control. Say from the code which equations share the formula; heat comes first. Name a cure as a candidate only. Any cure comes behind a key.
