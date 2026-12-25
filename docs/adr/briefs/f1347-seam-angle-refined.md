# Brief: F-1347 (lead, 2026-12-23)

Branch: f1347-seam-angle-refined
Items: F-1347
ADR: 1422
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 2; 163991

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal The largest angle of an offset-seam passage of the two 120 mm fans no longer grows as the mesh is refined, behind a new opt-in, and the flow on the new mesh agrees with that on today's.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md 26929
- docs/adr/1417-f1319-registration-counts-for-the-offset-seam-fan-passage.md 13640
- docs/adr/1397-f1324-registration-convection-scheme-of-the-computer-fan.md 25740
- crates/rcfd-mesh/src/fan_offset.rs 41144
- crates/rcfd-api/tests/offset_seam_counts_f1319.rs 8763
- crates/rcfd-api/tests/fan_convection_scheme_f1324.rs 31736

## Task

> F-1347, ADR 1422, "The angle of an offset-seam fan passage does not grow as the mesh is refined". Acceptance: Every limit not stated here is registered in the ADR before the run. For ComputerFan::default() and rom_reference() a family of at least four meshes with a constant ratio, from about 45000 to at least 600000 cells, stays at or below 70 degrees and a skewness of 4, and the largest angle of the finest is not above that of the coarsest by more than a registered amount; first the ADR shows where the largest angle sits (you say near the two upstream nodes of the seam) and why it grows. The cure is a new opt-in of the construction; every mesh that can be built today keeps its hash. The steady flow of one passage on the new mesh and on today's agrees within a registered limit in torque and total rise. If no construction with the present topology does it, the ADR shows that and names what would.
> This matters for the fans: the default fan's mesh F has 70.8 degrees, and its pressure rise is still not mesh independent (ADR 1397). New branch f1347-seam-angle-refined off lead-batch20-1223. Brief and registration alone before code; at least two mutations; no edit of an existing test, golden, mutation patch or recorded value; 2 jobs, 2 threads; no push; no hosted runs before 19:00. When I announce the Studio phase of the landing, finish the running build and start nothing new until I say so.
