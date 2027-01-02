# Brief: F-1804, the pipe wedge of one cell that runs away (lead, 2027-01-01)

Branch: f1804-pipe-wedge
Items: F-1804
ADR: 1860
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 146084

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1860](../1860-f1804-registration-the-pipe-wedge-of-one-cell.md).

## Goal

A pipe drawn as a wedge of one cell, with `velocity = "symmetry"` on both sides, runs away in steady `k_omega_sst` at 0.05 to 0.35 rad and settles from 0.5 rad. Prove or refute that the coupling of the velocity components at the oblique sides does it; a growth factor of the sweep is a strong proof. Then a form that holds in `simple` and `simplec`, behind a key; the default stays. Look at the sides as a rotational periodic pair too.

## Reading list

- crates/rcfd-fv/src/simple.rs 105339
- crates/rcfd-fv/src/plane_coupling.rs 4310
- docs/adr/1506-f1234-registration-per-component-pressure-coupling.md 18722
- docs/adr/1573-f1249-registration-symmetry-planes-that-do-not-depend-on-the-orientation.md 17713
