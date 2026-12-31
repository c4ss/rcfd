# Brief: F-1580, the field store keeps the points of a moving mesh (lead, 2026-12-27)

Branch: moving-mesh-field-store
Items: F-1580
ADR: 1666
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 89725

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> Register before any code: the change of the file format (old stores stay readable, stores of runs without motion keep every byte), what a stored state holds (the points; the connectivity again only if it changed, with room for a later change of mesh during a run, F-1509), limits of memory and disk, limits fixed in advance. Then the smallest code that does it. Stay out of the motion code of dynmesh.rs. No edit of existing tests, goldens or mutation patches: if a test holds the refusal of today, stop at that point and give the exact change as a patch for the maintainer.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-tsstore/src/lib.rs 57526
- crates/rcfd-api/src/fieldstore.rs 8006
- crates/rcfd-api/tests/fieldstore_w47c.rs 7680
