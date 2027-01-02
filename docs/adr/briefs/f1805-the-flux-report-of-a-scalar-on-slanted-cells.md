# Brief: F-1805, the flux report of a scalar on slanted cells (lead, 2027-01-01)

Branch: f1805-scalar-flux-slanted
Items: F-1805
ADR: 1861
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 32000

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1861](../1861-f1805-registration-the-flux-report-of-a-scalar-on-slanted-cells.md).

## Goal

The flux report of a scalar gives the flux of the equation that was solved.

## Reading list

- crates/rcfd-fv/src/scalar.rs 21000
- docs/adr/1797-f1741-registration-the-wall-heat-of-a-gas-on-slanted-cells.md 11000

## Task

Add the part of the diffusion along a slanted wall face to the report. Row: the fluxes of all boundaries plus the source are zero to the residual, on cells slanted at the wall. Say in the text which printed values change and by how much. Say whether prism layers that stand square on the wall are affected at all.
