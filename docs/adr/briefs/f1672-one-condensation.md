# Brief: F-1672, tightening, loads and load states share one condensation (lead, 2026-12-31)

Branch: f1672-one-condensation
Items: F-1672
ADR: 1754
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 80672

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> Tightening and loads (and the load states of F-1656) share one condensation wherever the free unknowns and the matrix of the bodies are the same; where they are not, condense again and say why in the report. Register limits first: answers within the limits of ADR 1724, equal bits on 1 and 4 threads, peak memory registered too, since keeping a condensation costs memory. Look at the 14 ms of L9 only if it falls out of the work.

## Reading list

- crates/rcfd-fem/src/contact/condense.rs 18987
- crates/rcfd-fem/src/preload.rs 23543
- crates/rcfd-fem/src/contact/keep.rs 16980
- crates/rcfd-api/src/solid_case/states_contact.rs 21162

## Task

As the goal says.
