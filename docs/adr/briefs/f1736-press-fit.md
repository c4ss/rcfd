# Brief: F-1736, a press fit gives the right pressure (lead, 2026-12-31)

Branch: f1736-press-fit
Items: F-1736
ADR: 1792
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 88500

The lead gave this work as messages; the agent filed it here. The reading list is the agent's.

## Goal

> A press fit between matching meshes gives the right pressure. Find the cause of the high pressures at single points; judge by the closed form of two thick rings, matching and non-matching, with and without a temperature that takes part of the fit away. The report gives the figure that is right on any mesh: force over the whole area and the closed share of it. A warning when the distance of the drawn meshes is not small against the interference. Then a key that leaves that distance out, and a mean normal at the nodes. Defaults stay bit for bit.

## Reading list

- crates/rcfd-fem/src/contact.rs 60000
- crates/rcfd-fem/src/tie/fit.rs 5000
- crates/rcfd-api/src/solid_case/fits.rs 3500
- crates/rcfd-api/src/solid_case/bodies.rs 20000

## Task

As the goal says. The checks and their limits are registered in the ADR before a hosted run.
