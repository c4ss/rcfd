# Brief: F-969 (lead, 2026-12-23)

Branch: f969-laminar-step
Items: F-969
ADR: 1379
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 4; 0; 64007

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list. An earlier brief of the item is [f969-bfs-re800-reattachment](f969-bfs-re800-reattachment.md) (ADR 1022).

## Goal

/goal Meet it. Rules: published values only from sources that are open to read and cited with table or page, more than one where they exist; state their spread before you set a limit; limits registered alone before any run. Mesh and scheme study so that the error of the comparison is separated from the mesh error; steady state shown, not assumed. A missed limit is a result, recorded as such.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0060-wave30b-incompressible-validation.md 26984
- docs/bfs-convergence-findings.md 8693
- crates/rcfd-api/tests/validation_bfs_step.rs 5747
- crates/rcfd-api/tests/validation_common/mod.rs 3566

## Task (the lead's message)

Next: F-969 "Laminar backward-facing step at Re_D 800: the reattachment length against the published values", ADR 1379, branch and worktree f969-laminar-step off lead-batch16-1223. Read its acceptance in docs/roadmap.json, and first look for earlier work on it (ADRs, notes, branches) and say what you found.

Run the cases hosted (a temporary workflow on a gate branch, matrix, at most 6 at a time: F-1310 uses up to 12), here only the compile check, 1 to 2 jobs. Order: brief with my words, registration, code if any, runs. Report to me after the registration only if a source is missing or the acceptance cannot be tested as written; otherwise go on to the end. No push but the gate branch.
