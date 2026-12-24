# Brief f1366-restart-mesh-from-file: a restart may take its mesh from the restart file

Branch: f1366-restart-mesh-from-file
Items: F-1366
ADR: 1450
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 135461

Filed by the agent with the lead's words; the lead's message gave a ceiling of 194023 bytes for the reading list and no other size. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal A 120 mm fan sector with offset_seam and k-omega SST that is stopped on one system goes on on the other, by the simplest route that gives it.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1431-f1353-registration-a-restart-file-goes-from-one-system-to-the-other.md 14045
- docs/adr/1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md 21693
- docs/adr/1029-f1096-registration-build-recipe-of-the-axial-fan-passage.md 35942
- docs/adr/0944-f1087-registration-native-mesh-file-in-the-f015-container.md 34475
- crates/rcfd-workspace/src/build/fan.rs 7272
- docs/process/tolerances.md 2978
- crates/rcfd-api/src/built.rs 4715

## Task

Item F-1366, "A restart may take its mesh from the restart file". Why: the maintainer's 120 mm fan with `offset_seam` or `offset_seam_refinable` still cannot go from one system to the other, because the generated mesh differs by up to 2.8e-2 R (ADR 1431).

Acceptance, every other limit registered in the ADR before the run: an opt-in key of the case's restart section takes the mesh stored in the file in place of the generated one (if the file does not hold the whole mesh, say what is missing and register how it is written, without changing the bytes of files written without the key); a 120 mm fan sector with offset_seam and k-omega SST that is stopped on one system goes on on the other, and 12 steps later differs from the uninterrupted run by at most a registered bound; the case's patches, zones, periodic pairs, layers and wall data are the file's, or a located error names what does not fit the case; the report and case.facts say where the mesh came from; without the key every byte and message stays.

If the same can be had more simply with the existing mesh file route (writing the mesh out and naming it as mesh.file), show that first and stop with a documented recipe instead of a key.

The registration is committed alone first. No edit of an existing test, golden or mutation patch (additive schema rows allowed); every `*.mutation.patch` checked at the end; at least two mutations; a proposal JSON. One Linux gate branch of its own with `-f only` is allowed and is deleted afterwards. At most 2 build jobs and 2 test threads, one cargo command at a time.
