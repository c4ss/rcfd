# Brief: F-1760, the convection of omega near walls (lead, 2026-12-31)

Branch: f1760-convection-of-omega
Items: F-1760
ADR: 1816
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 105782

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1816](../1816-f1760-registration-the-convection-of-omega-near-walls.md).

## Goal

One key, off by default and then bit for bit as today, that rebuilds the face value of omega in its convection from a quantity that hardly changes near a wall.

## Reading list

- crates/rcfd-turb/src/sst.rs 42735
- crates/rcfd-turb/src/wall.rs 30752
- crates/rcfd-fv/src/convection.rs 32295

## Task

Limits before the code. A planted fault that a named test catches. Documentation of the key or the hint. What does not fit is reported as it is.
