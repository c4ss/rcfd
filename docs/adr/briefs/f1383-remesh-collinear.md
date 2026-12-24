# Brief: F-1383 (lead, 2026-12-24)

Branch: f1383-remesh-collinear
Items: F-1383
ADR: 1477
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 102811

## Goal

/goal The surface remesher leaves no triangle whose three points lie in a line, the step that makes one is shown by a test that switches it alone, and a surface that holds none today keeps its bits.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1468-f1377-registration-the-stl-surface-that-gives-no-mesh-on-linux.md 15955
- docs/adr/0030-wave19b-meshing.md 28755
- crates/rcfd-mesh/src/surface_remesh.rs 30180
- crates/rcfd-io/tests/stl_no_mesh_f1377.rs 11882

The base is 4d2d2e795: the tip of F-1377, 9838f0a99, merged with lead-batch20-1223 at 6f5b8671b.

## Task, in the lead's words

> F-1383, ADR 1477: "The surface remesher leaves no triangle whose three points lie in a line". Acceptance, every other limit registered before the run: the step that makes such a triangle is shown by a test that switches it alone (your reading: the edge flip lacks the check of the collapse); of the 202 variants of F-1377 and at least two held-out families none leaves such a triangle; a surface that holds none today keeps its bits (surveyed over all shipped and tested remeshed surfaces on Windows and Linux). For surfaces that do hold one today and are still meshed, results would move: count them; if any belongs to a shipped case or a recorded value, make the check an opt-in and put the default to the maintainer as a question, with the list; if none does, it may be the default because there the present surface is a defect that the mesher refuses or repairs. No edit of an existing test, golden or mutation patch. New branch f1383-remesh-collinear in a new worktree from your tip merged with lead-batch20-1223. Rules as before; at most 2 build jobs and 2 test threads, WSL in your own folder and never shut down. Hand-back with tip and what is not proven.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; no push, no merge into main, no
commit trailers.
