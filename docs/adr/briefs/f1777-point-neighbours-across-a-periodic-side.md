# Brief: F-1777, the point neighbours across a periodic side (lead, 2027-01-01)

Branch: f1777-points-across-seam
Items: F-1777
ADR: 1833
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 23831

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1833](../1833-f1777-registration-the-point-neighbours-across-a-periodic-side.md).

## Goal

With `point_neighbours`, a cell at a periodic side takes the cells that it touches across that side, at the place of their images and with turned vectors.

## Reading list

- crates/rcfd-fv/src/point_fit.rs 7225
- crates/rcfd-fv/src/geometry.rs 16606

## Task

Repair the search, check the slope by hand for a shift and a sector, and the channel against `upwind`. Meshes without periodic sides keep their bits. Say "Results change".
