# Brief: F-1342 (lead, 2026-12-23)

Branch: f1342-tet-refinement-runaway
Items: F-1342
ADR: 1444
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 148137

## Goal

/goal The two known misses of ADR 1405 pass, a new held-out sweep of 100 variants each of p1 and the long cylinder has none above 85 degrees or without a mesh on Windows and Linux, and no surveyed mesh within the limit changes.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1405-f1328-registration-the-default-tet-mesh-keeps-its-quality-limit.md 38248
- docs/roadmap/proposals/1405-F-1328.json 1725
- crates/rcfd-mesh/src/tetmesh.rs 62651
- crates/rcfd-mesh/src/tetmesh/face_angle.rs 13869
- crates/rcfd-mesh/tests/tet_limit_f1328.rs 15605

The base is lead-batch20-1223 at e32678afe.

## Task, in the lead's words

> Next item, please: F-1342, ADR 1444: follow-up tet-refinement-runaway in docs/roadmap/proposals/1405-F-1328.json (read ADR 1405 with its addenda, and the approved switch of the default, item 39). New branch f1342-tet-refinement-runaway in a new worktree from lead-batch20-1223 (e32678afe). Note its key clause: no surveyed mesh within the limit changes, and a new held-out sweep of 100 variants each, registered before it runs. Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch; git apply --check for every *.mutation.patch in the repository at the end (that was missed elsewhere today); proposal JSON; hand-back with tip and what is not proven. Fixtures small, the sweep in parts that run side by side but within 2 jobs/2 threads. No push; a Linux half of the sweep may run hosted on your own gate branch, delete it afterwards.

The acceptance as proposed in `docs/roadmap/proposals/1405-F-1328.json`:

> when the first refinement ends without a mesh, the spaced one is tried; when no filling keeps the volume quality, one with positive cells that meets the limit is taken; no surveyed mesh within the limit changes; the two known misses of ADR 1405 pass, and a new held-out sweep of 100 variants each of p1 and the long cylinder has none above 85 degrees or without a mesh on Windows and Linux.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; defaults keep their bits except what
the acceptance asks; no push, no merge into main, no commit trailers.
