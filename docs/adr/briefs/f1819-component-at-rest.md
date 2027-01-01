# Brief: F-1819, a velocity component that is zero and the residual (lead, 2027-01-01)

Branch: f1819-component-at-rest
Items: F-1819
ADR: 1875
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 44354

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's. `simple.rs`, `coupled.rs` and `sim.rs` were searched and read in parts.

Registration: [ADR 1875](../1875-f1819-registration-a-velocity-component-that-is-zero-and-the-residual.md).

## Goal

A settled run with a velocity component that is zero in the whole flow is not called "not a solution", and the run names the key that lets it converge.

## Reading list

- crates/rcfd-api/src/residual_growth.rs 9697
- crates/rcfd-api/src/pressure_floor.rs 8822
- docs/adr/1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md 25835

## Task

First read how the norm is scaled and whether a key cures it already. Then only the false warning and a hint that names the key. Defaults keep their bits. No existing test is edited.
