# Brief: F-1806, the heat report of constant density on slanted cells (lead, 2027-01-01)

Branch: f1806-heat-flow-slanted
Items: F-1806
ADR: 1862
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 20000

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1862](../1862-f1806-registration-the-heat-report-of-constant-density-on-slanted-cells.md).

## Goal

The heat through a wall with constant density can be read as the heat of the equation that was solved.

## Reading list

- crates/rcfd-fv/src/energy.rs 11000
- docs/adr/1861-f1805-registration-the-flux-report-of-a-scalar-on-slanted-cells.md 9000

## Task

First list which existing tests and examples a repair would move, and by how much. Then put the repaired form beside today's in one commit that changes no test. The lead takes the list to the maintainer.
