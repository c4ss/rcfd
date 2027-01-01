# Brief: F-1754, two walls equally near a cell (lead, 2027-01-01)

Branch: f1754-nearest-wall
Items: F-1754
ADR: 1810
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 160892

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1810](../1810-f1754-registration-two-walls-equally-near-a-cell.md).

## Goal

Say which models let rounding choose the wall of a corner cell, on which cells, and by how much it matters. Only then a repair, as a setting; today's results stay the default.

## Reading list

- crates/rcfd-turb/src/kepsilon.rs 44413
- crates/rcfd-turb/src/sa.rs 46962
- crates/rcfd-turb/src/sst.rs 40798
- crates/rcfd-turb/src/les.rs 13528
- crates/rcfd-turb/src/sst/moving.rs 15191

## Task

Run D1 to D4 and add the numbers to the record before code is written. The variable-density solver is left out: F-1585 brings the choice there.
