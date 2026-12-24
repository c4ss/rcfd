# Brief: F-1237 (lead, 2026-12-24)

Branch: f1237-rim-edge-split
Items: F-1237
ADR: 1449
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 1; 139341

Written down by the agent from the lead's message of 2026-12-24, which is the order.

## Goal

/goal On ADR 1243's piston P-F, and on ADR 1165's P-R with the default collapse rule, no edge on a box-edge line stays longer than 2 h0 for more than a fixed number of steps, and the smallest mean ratio after every step and event is at least 0.25; ADR 1243's other checks hold and every default keeps every bit.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md 45467
- docs/adr/1165-f305-registration-remeshing-in-the-case-tree.md 33842
- docs/adr/1243-f1233-registration-remeshing-fast-piston-collapse-rule.md 32774
- crates/rcfd-api/tests/remeshing_fast_piston_f1233.rs 8241

## Task

> Next item: F-1237, ADR 1449: "Local remeshing splits a long edge of the piston's rim that a nearby band point protects". Acceptance (docs/roadmap.json): on ADR 1243's piston P-F, and on ADR 1165's P-R with the default rule, no edge on a box-edge line stays longer than l_max = 2 h0 for more than a number of steps fixed in the registration, and the smallest mean ratio after every step and every event is at least 0.25 (ADR 1243 measured 0.204, set by a cell on such an edge), with ADR 1243's other checks still met and every default bit-identical. Every other limit is registered in the ADR before the run. Read ADR 1243 with its addenda, ADR 1165 and docs/process/agent-rules.md first. If the remedy would change the result of a default, it becomes an opt-in key and the flip is named as a question for the maintainer. New branch f1237-rim-edge-split in a new worktree from lead-batch20-1223 (6b12c4f16 or later). Rules as before: brief and registration committed alone first, reading list under 194023 bytes; clean-room; no edit of an existing test, golden or mutation patch; every *.mutation.patch checked with --check at the end; at least two mutations; proposal JSON; hand-back with tip and what is not proven. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.
