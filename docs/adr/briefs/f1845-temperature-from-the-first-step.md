# Brief: F-1845, a temperature in time keeps its value from the first step (lead, 2027-01-02)

Branch: f1845-temperature-from-the-first-step
Items: F-1845
ADR: 1901
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 27690

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1901](../1901-f1845-registration-a-temperature-in-time-keeps-its-value-from-the-first-step.md).

## Goal

A temperature in a run in time keeps its value from the first step on, by default. This item compares the ways and counts what each changes; the maintainer chooses.

## Reading list

- crates/rcfd-fv/src/energy.rs 10434
- crates/rcfd-fv/src/scalar.rs 17256

## Task

Compare `removed` as the default of the temperature in time with a start flux that closes, on the cylinder of F-1803, uniform and hot. Say whether what is left after 80 steps is the start or the lag of the flux. Measure the order in time of both and of today in a flow with a known solution. Read and then try the variable-density solver, moving meshes and restart. Count the existing tests that each way changes, on GitHub, with the default of the schema flipped. No default changes before the maintainer has chosen. Nothing runs before F-1803 is green.
