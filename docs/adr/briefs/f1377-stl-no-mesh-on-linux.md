# Brief: F-1377 (lead, 2026-12-24)

Branch: f1377-stl-no-mesh-on-linux
Items: F-1377
ADR: 1468
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 187508

## Goal

/goal The STL surface (0.25, 0.05, 0.5) of the F-306 sweep gives a valid mesh within 85 degrees on Windows and Linux, its cause shown by a test that switches it alone, and every input that gives a mesh today keeps it.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1458-f325-registration-linux-fingerprints-of-the-f306-inputs.md 13685
- docs/adr/1444-f1342-registration-the-tet-mesher-repairs-where-the-refinement-runs-away.md 11837
- docs/adr/1405-f1328-registration-the-default-tet-mesh-keeps-its-quality-limit.md 40170
- crates/rcfd-mesh/src/tetmesh.rs 63803
- crates/rcfd-mesh/src/tetmesh/face_angle.rs 14279
- crates/rcfd-mesh/tests/tet_runaway_f1342.rs 9333
- crates/rcfd-io/tests/tet_linux_f325.rs 9599
- crates/rcfd-io/tests/tet_fold_f306.rs 8763

The base is lead-batch20-1223 at a4e7038bb, which holds f857-linux-mesh-values (bccd0b54d).

## Task, in the lead's words

> A new find in your field: F-1377, ADR 1468: "The STL (0.25, 0.05, 0.5) of the F-306 sweep gives a mesh on Linux". Seen by F-325 (ADR 1458, branch f857-linux-mesh-values, bccd0b54d, merging into batch 20 now; it contains your F-1342): on Linux "Steiner point budget exhausted", with the steep-face repair on and off, glibc 2.35 and 2.39; Windows meshes it with 3499 cells. Your fix for a refinement that runs away does not reach it. Acceptance, every other limit registered before the run: the cause is found and shown by a test that switches it alone; the input gives a valid mesh on both systems, also under at least 100 last-digit changes of other C libraries per system (your sweep method) and for at least two held-out inputs of the same family; worst faces within the present limit; every input that gives a mesh today keeps its bits on Windows and its recorded value on Linux (tetmesh_linux_f325, tet_linux_f325). New branch f1377-stl-no-mesh-on-linux in a new worktree from lead-batch20-1223 merged with f857-linux-mesh-values. Rules as before; WSL in your own folder, never shut it down; at most 2 build jobs and 2 test threads, one cargo command at a time; all mutation patches checked; hand-back with tip and what is not proven. No push.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; no push, no merge into main, no
commit trailers.
