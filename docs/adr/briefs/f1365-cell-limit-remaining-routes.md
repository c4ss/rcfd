# Brief: F-1365 (lead, 2026-12-24)

Branch: f1365-cell-limit-remaining-routes
Items: F-1365
ADR: 1448
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 166296

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal mesh.partition, mesh.inflate, mesh.refine, run.check, check_case_mesh, preview_mesh, build_mesh and edit_case judge the cell limit before they build a mesh, or the ADR says why one does not, and every reply at or below the limit has equal bytes.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1443-f1362-registration-the-cell-limit-in-the-other-calls-that-build-a-mesh.md 10921
- docs/roadmap/proposals/1443-F-1362.json 1318
- crates/rcfd-api/src/refine.rs 7997
- crates/rcfd-api/src/inflate.rs 5150
- crates/rcfd-api/src/mesh_preview.rs 33333
- crates/rcfd-api/src/service/case_tools.rs 8655
- crates/rcfd-workspace/src/build.rs 24507
- crates/rcfd-workspace/src/build/registry.rs 6996
- crates/rcfd-workspace/src/build/solid.rs 15235
- crates/rcfd-workspace/src/build/fan.rs 7272
- crates/rcfd-workspace/src/build/refined.rs 6497
- crates/rcfd-workspace/src/write.rs 8925
- crates/rcfd-workspace/src/facts.rs 5679
- crates/rcfd-api/tests/cell_limit_other_routes_f1362.rs 6043
- crates/rcfd-mcp/tests/cell_limit_other_routes_f1362.rs 3427

## Task

> Next item: your follow-up, now F-1365, ADR 1448: the same limit for mesh.partition, mesh.inflate, mesh.refine, run.check and the project tools check_case_mesh, preview_mesh, build_mesh and edit_case (acceptance in docs/roadmap/proposals/1443-F-1362.json). For mesh.refine and mesh.inflate say in the registration which count is compared (the result's, as far as it is known before building). Where a tool has no max_cells argument, do not add one that changes a tool list golden beyond an additive row; if a route has no limit by design, say so and leave it. New branch f1365-cell-limit-remaining-routes in a new worktree from your 3762cb32c merged with lead-batch20-1223. Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch; replies under the limit byte-identical; every *.mutation.patch checked at the end; mutations; proposal JSON; hand-back with tip and what is not proven. Also run once the files you left out after moving the guard (case_facts_estimate_cgrid_adr0846, the design files, rcfd-mcp files). Tests of yours ask for small meshes only. At most 2 build jobs and 2 test threads, one cargo command at a time. You may remove your own build folder f1359-target. No push.
