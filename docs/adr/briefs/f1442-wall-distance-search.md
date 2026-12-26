# Brief: F-1442 (lead, 2026-12-26)

Branch: wall-distance-search
Items: F-1442
ADR: 1578
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 92535

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's.

## Goal

/goal The nearest-wall search of a moving mesh no longer compares every cell with every wall triangle, gives the same bits as today in every case, and is measured to be faster on a sliding SST case, in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042
- docs/process/tolerances.md 2978
- docs/adr/1273-f1046-registration-sst-on-the-sliding-mesh.md 29365
- crates/rcfd-turb/src/wall.rs 31252
- crates/rcfd-turb/src/sst/moving.rs 13898

## Task

> First measure the share of a step it takes; if it is under a third, stop and tell me. The search tree only prunes; the distance itself must come from the same function on the same triangles, and ties must resolve as now, so the bits are equal. Test equality on random and degenerate sets (coincident triangles, points on an edge, cells touching the wall) and on a real sliding case, on Windows and Linux; a planted fault that prunes too much must be caught. Timing on a hosted machine, both versions in the same job, at least three repeats each. No existing test, golden entry or planted fault edited; no key; no default changed. 4 job hours.
