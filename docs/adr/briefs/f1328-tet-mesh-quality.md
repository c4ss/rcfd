# Brief: F-1328 (lead, 2026-12-23)

Branch: f1328-tet-mesh-quality
Items: F-1328
ADR: 1405
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 217365

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal The default tet mesh stays at or below 85 degrees on Windows and Linux: the cause of the difference named, the same bits where that is possible without changing a Windows mesh, otherwise a local improvement that leaves every mesh that meets the limit today bit-identical; the quality report names the worst face when the limit is missed.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1380-f1311-registration-the-integration-tests-on-linux.md 14336
- docs/adr/0137-linux-gate-platform-values.md 14738
- docs/adr/0143-job48i-native-runner-start-unix-zombies-linux-known-misses.md 35567
- crates/rcfd-mesh/src/tetmesh.rs 59858
- crates/rcfd-mesh/src/surface_remesh.rs 30180
- crates/rcfd-mesh/src/quality.rs 18304
- crates/rcfd-mesh/tests/tetmesh.rs 9072
- crates/rcfd-io/tests/w41d_tet_quality.rs 19271

## Task

> F-1328, "The default tet mesh keeps its quality limit on every system", ADR 1405. Found by F-1311 (ADR 1380): the test p1 of tetmesh is ignored on Linux as a known miss (ADR 0143), because the default tetrahedral mesh there has a face at 86.06 degrees, above the 85 degree limit; Linux users can meet it.
> Acceptance: Every limit not stated here is registered in the ADR before the run. The cause of the difference between the systems is named (the first step at which the two meshers part, for example a sort of equal keys, a hash order, or a last digit from sin/cos/pow of the C library); if it can be removed without changing any mesh on Windows, both systems give the same mesh bits; if not, the worst face stays at or below 85 degrees on both over a registered set of at least ten default meshes of different shapes and sizes, by a local improvement that leaves every mesh that meets the limit today bit-identical on Windows; the report of mesh quality names the worst face when the limit is missed.
> First list by reading how many default tet meshes of the shipped cases and tests lie between 80 and 85 degrees on Windows: a mesh that passes by luck is the same fault. Do not remove the ignore in the existing test p1 yourself: propose the text for the maintainer.
> The Linux side runs hosted (at most one job at a time, many are queued). Base lead-batch19-1223, new branch f1328-tet-mesh-quality; brief and registration alone before code; at least two mutations; 2 jobs, 2 threads locally.
