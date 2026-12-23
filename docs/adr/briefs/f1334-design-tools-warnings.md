# Brief: F-1334 (lead, 2026-12-23)

Branch: f1334-design-tools-warnings
Items: F-1334
ADR: 1407
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; 14341

The lead gave this work in three messages, not as a file; the agent filed them here. The lead's words stand under "Task". The goal line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal `design.run_study`, `design.evaluate` and `design.run_map` return the set-up rules that `rcfd check` shows for the cases they run, in the service, through MCP and in project mode; nothing else changes.

## Reading list

- docs/process/agent-rules.md 14341

## Task

> Next is your own follow-up: F-1334, "The design tools show the rule warnings of the cases they run", ADR 1407. Acceptance: Every limit not stated here is registered in the ADR before the run. design.run_study, design.evaluate and every other design.* command that runs or evaluates a case returns the same `rules` field as study and map, in the service and through MCP; for each point the ids equal those of `rcfd check` with that point's setting, in the same order; rule errors act as today; every existing field, table, ledger entry and exit code is unchanged, shown by a comparison of base and branch; a ledger or journal written before still reads; Studio shows nothing false where it uses these replies (by reading; no Studio change here).
> Read first: ADR 1400, ADR 1376 with branch f1302-design-tools-ledger (fd8da18c3, held for the maintainer: it changes the same tools; keep your change mergeable with it and name the conflicts).
> Base lead-batch19-1223 at 3cb7dd40b or later, new branch f1334-design-tools-warnings. Brief and registration alone before code; at least two mutations. No edit of an existing test, golden, mutation patch or recorded value: if a tool description or a golden would have to change, stop with the exact text. baseline_hashes are never re-recorded. 2 jobs, 2 test threads. Do not push.

The lead's choices after the agent's first report, before any code:

> (1) B: `rules` only when at least one rule fired in the cases this call ran. No golden row changes. Document in the field's place in docs that a missing key means "none fired in the cases this call ran", and that answers from the store are not evaluated again.
> (3) Your three commands, the point naming with {"index","condition"} for a study and the point index for a map, and the treatment of stored results: yes, register them so. Add one row where a rule fires at some points only and one where a rule fires in one condition only.

Choice (2) of that message (project mode without information-level rules) rested on a wrong statement of the agent and was replaced:

> (2') is confirmed: project mode reads `rules` from runs/<id>/check.json, and the acceptance is the same in both modes, information rules included. Fallback as you wrote it; let the reply say which points came from the fallback, so that nobody takes a shorter list for the full one, and give it a test row. Also one row: a missing or unreadable check.json is named, never read as "no rule fired".
