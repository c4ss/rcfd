# Brief: F-1774, slopes in the cells at a periodic seam (lead, 2027-01-01)

Branch: f1774-periodic-slope
Items: F-1774
ADR: 1830
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 39198

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1830](../1830-f1774-registration-slopes-in-the-cells-at-a-periodic-seam.md).

## Goal

Measure how much the wrong slope in the cells at a periodic seam changes forces, pressure loss and heat on a general case. Below 1 %: repair the friction report and add a line to the docs. Above: one setting for all solvers and equations, off by default.

## Reading list

- crates/rcfd-fv/src/wall_offset.rs 3296
- crates/rcfd-fv/src/gradient.rs 35902

## Task

Run S1 to S4 and record them before any code is written.
