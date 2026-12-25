# Brief: F-1358 (lead, 2026-12-24)

Branch: f1358-nonfinite-coupled-exit
Items: F-1358
ADR: 1437
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 1; 133024

The lead gave this work in a message, not as a file; the agent filed it here. The lead's words stand under "Task"; the size line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal A moving case with an implicit or strong coupling whose flow is not finite ends with the state `diverged` and exit code 6, as the explicit one does, with a message that names the step and the coupling's iteration; runs that stay finite keep every byte.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1410-f1336-registration-a-step-that-diverged-is-an-error-of-step-explicit.md 17446
- crates/rcfd-fv/src/motion_coupling.rs 11199
- crates/rcfd-fv/src/fsi.rs 18003
- crates/rcfd-api/src/runctl.rs 34087
- crates/rcfd-fv/tests/diverged_step_f1336.rs 19941
- crates/rcfd-api/tests/diverged_step_case_f1336.rs 16309

## Task

> F-1358, ADR 1437: a non-finite flow in implicit and strong coupling ends as `diverged` with exit code 6 instead of `failed` with 1. New branch f1358-nonfinite-coupled-exit in a new worktree from your 818a2579b merged with lead-batch20-1223. Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch (if one pins the old code, name file, line, old and new text and stop there); runs that stay finite byte-identical; every *.mutation.patch checked at the end; mutations; proposal JSON; hand-back with tip and what is not proven. a08ddf3a takes F-1357 (the service's background run) at the same time; keep out of the service. At most 2 build jobs and 2 test threads, one cargo command at a time. No push.

The acceptance of the proposal:

> Every limit not stated here is registered in the ADR before the run. A case with an implicit or strong coupling whose velocity is not finite ends today with the state failed and exit code 1, the explicit one with diverged and 6. All end as diverged with exit code 6 and a message that names the step and the coupling's iteration; runs that do not diverge keep every bit; an existing test that pins failed is reported with its text. At least one mutation.
