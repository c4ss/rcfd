# Brief: F-1782, the nearest wall across a periodic side (lead, 2027-01-01)

Branch: f1782-wall-distance-across-seam
Items: F-1782
ADR: 1838
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 30419

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1838](../1838-f1782-registration-the-nearest-wall-across-a-periodic-side.md).

## Goal

The distance to the nearest wall counts walls behind a periodic side, in every model and output that uses it.

## Reading list

- crates/rcfd-turb/src/wall.rs 30419

## Task

Measure the true size, check the distance against a search by hand, find the users and the tests that move, then repair. If stored values move, as a key that is off, with a warning.
