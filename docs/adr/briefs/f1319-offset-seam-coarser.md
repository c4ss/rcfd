# Brief: F-1319 (lead, 2026-12-23)

Branch: f1319-offset-seam-coarser
Items: F-1319
ADR: 1417
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 126120

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal The two 120 mm fans stay at or below 70 degrees and a skewness of 4 on at least three registered sets of counts between 40000 and 200000 cells with offset seams, and there is a mesh family with a constant ratio for mesh studies.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1367-f1267-registration-c-grid-fan-passage-angle-and-its-lower-bound.md 26097
- docs/adr/1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md 26929
- crates/rcfd-mesh/src/fan_offset.rs 41144
- crates/rcfd-api/tests/offset_seam_f1300.rs 15911

## Task

> Next: F-1319, ADR 1417, "An offset-seam fan passage that keeps 70 degrees on coarser meshes". Acceptance: Every limit not stated here is registered in the ADR before the run. ComputerFan::default() and rom_reference() with c_grid_construction = offset_seam stay at or below 70 degrees and a skewness of 4 on at least three registered sets of counts between 40000 and 200000 cells, or the ADR names the faces that prevent it (thin end-wall cells warped over long span cells are the known candidate) with their measured values; the mesh of the counts of F-1300 keeps its hash.
> Read ADR 1368 (F-1300), 1367 (F-1267), 1412 (F-1338 uses such meshes: C, M and F of rom_reference; list their angles, since a mesh family with a constant ratio that stays below the limits is what the fan studies need most). Defaults keep every bit; a change of the construction goes behind the opt-in that exists, and if meshes that a user can build today with offset_seam would change, stop and tell me which.
> Base: lead-batch20-1223, new branch f1319-offset-seam-coarser. Brief and registration alone before code; at least two mutations; no edit of an existing test, golden, mutation patch or recorded value; 2 jobs, 2 threads; no push; no hosted runs before 18:00.
