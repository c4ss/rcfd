# Brief: F-1362 (lead, 2026-12-23)

Branch: f1362-cell-limit-other-routes
Items: F-1362
ADR: 1443
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 169179

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal settings.validate, mesh.check and design_create_variant judge the cell limit before they build a mesh, case.facts accepts a case with excluded zones that a run accepts, and every reply at or below the limit has equal bytes.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1439-f1359-registration-the-cell-limit-is-judged-before-the-mesh-is-built.md 17266
- docs/adr/1371-f1292-registration-the-design-loop-varies-a-build-parameter.md 22031
- crates/rcfd-api/src/facts.rs 39415
- crates/rcfd-api/src/mesh_preview.rs 32795
- crates/rcfd-api/src/mesh_exclude.rs 7456
- crates/rcfd-api/src/design/meshes.rs 10560
- crates/rcfd-api/tests/cell_limit_before_build_f1359.rs 16803
- crates/rcfd-mcp/tests/cell_limit_before_build_f1359.rs 8512

## Task

> Next item, please: your follow-up as F-1362, ADR 1443: a limit before the build in settings.validate, mesh.check and design_create_variant, and case.facts must not refuse a case with excluded zones that a run accepts (put the id into 1439-F-1359.json). New branch f1362-cell-limit-other-routes in a new worktree from f1359-cell-limit-before-build. Same rules as for F-1359, also no big mesh in any test, control or mutation. At most 2 build jobs and 2 test threads, one cargo command at a time. No push.
