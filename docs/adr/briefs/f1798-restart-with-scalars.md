# Brief: F-1798, restart files that hold scalars (lead, 2027-01-01)

Branch: f1798-restart-with-scalars
Items: F-1798
ADR: 1854
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 70699

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1854](../1854-f1798-registration-restart-files-that-hold-scalars.md).

## Goal

A steady run with scalars is stopped and continued without loss, laminar or turbulent; the same for the temperature of F-1796.

## Reading list

- crates/rcfd-api/src/sim/restart.rs 66007
- crates/rcfd-api/src/restart.rs 4692

## Task

Short registration, own branch. Defaults keep every bit. No existing test is edited.
