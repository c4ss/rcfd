# Brief: F-1766, a limiter that leaves a smooth curved profile alone (lead, 2027-01-01)

Branch: f1766-limiter-around-the-points
Items: F-1766
ADR: 1822
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 141156

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's. `crates/rcfd-api/src/schema.rs` was searched, not read.

Registration: [ADR 1822](../1822-f1766-registration-a-limiter-that-leaves-a-curved-profile-alone.md).

## Goal

One more value of `solver.linear_upwind_limiter`, default unchanged, whose error in a channel of tetrahedra falls with the cells as it does without a limiter, and which still holds a case that diverges without one.

## Reading list

- crates/rcfd-fv/src/gradient.rs 35902
- crates/rcfd-fv/src/simple.rs 105254

## Task

Limits before the code. A planted fault that a named test catches. Documentation of both values. What does not fit is reported as it is.
