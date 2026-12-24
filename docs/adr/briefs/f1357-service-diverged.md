# Brief: F-1357 (lead, 2026-12-24)

Branch: f1357-service-diverged
Items: F-1357
ADR: 1436
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 72715

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A run of the service that diverged is reported as diverged.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1410-f1336-registration-a-step-that-diverged-is-an-error-of-step-explicit.md 17446
- docs/adr/1425-f1349-registration-a-runaway-of-the-turbulence-quantities-can-end-the-run.md 13619
- docs/service-protocol.md 22633

## Task

Next item: F-1357, ADR 1436: "The service reports a diverged background run as diverged" (acceptance: follow-up in docs/roadmap/proposals/1410-F-1336.json on branch f1336-diverged-step-is-an-error, 818a2579b, which is merging into batch 20 now). Seen: the service's background run gives a diverged run as `finished` with the outer `converged` true. Look also at what you found: the older ends of the service worker send the `error` event after the state change, so run.wait can return first; include it if it belongs to the same place, otherwise name it as a follow-up. New branch f1357-service-diverged in a new worktree from f1336-diverged-step-is-an-error merged with lead-batch20-1223. Same rules: brief and registration committed alone first, reading list under 194023 bytes; no edit of an existing test, golden or mutation patch (if one pins the wrong state, name file, line, old and new text and stop there); every *.mutation.patch checked with --check at the end; mutations; proposal JSON; hand-back with tip and what is not proven. a9fca839 takes F-1358 (exit code of non-finite coupled runs) at the same time; keep to the service. At most 2 build jobs and 2 test threads, one cargo command at a time. No push.

The acceptance of the proposal: Every limit not stated here is registered in the ADR before the run. A run started in the service whose divergence guard trips is reported today with the state finished and the outer converged true, the guard's message only in simulation.stop_reason. State, flag and event say diverged, with the message; what Studio and the MCP tools show of it is looked at and named; a run that ends well keeps its answer. At least one mutation.
