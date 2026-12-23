# Brief: F-1281 (lead, 2026-12-22)

Branch: f1281-engine-cancel
Items: F-1281
ADR: 1370
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not stated; not stated; not stated; not stated; 33590

Filed by the agent with the lead's words; the lead's message gave no size and no reading list.

## Goal

/goal Meet it. Take MCP's cancellation page (you have the copies) as the source for the first clause. You found that today's server handles one message at a time: say first how a cancel can reach a running request, with the smallest change, and what that does to the order of answers for clients that never cancel. A cancelled read must not cancel a run (that needs cancel_run's permission). If the item is too large for one branch, propose a split into an engine part and a Studio part before the registration and tell me. f1239-runner-ready of another agent changes ensure in client.rs: build on what batch 15 holds of it.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/studio-guardrails.md 17551

## Task

F-1281, new item, deps F-808, F-810, F-832, phase as F-832, ADR 1370, branch and worktree f1281-engine-cancel off lead-batch15-1222 (727bc508a). Write only.

Title: Cancel entry points in the engine, and every long Studio operation on the one progress and cancel mechanism.

Acceptance: Every limit not stated here is registered in the ADR before the run. rcfd-mcp accepts `notifications/cancelled` for a running request and answers nothing further for it; the run service has a cancel for `mesh.check`, `run.check` and `run.series`. After a cancel the work stops in the engine within a registered time, shown by the engine's own record and not only by the Studio dropping the answer. The start of a project server can be aborted at any point and leaves no process and no lock. Creating and duplicating a case and the run-control actions use the same progress and cancel mechanism. For every operation over the threshold of F-832, a test cancels it part way and finds the project folder byte for byte as before. A client that never cancels sees unchanged answers.

Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. No edits of existing tests or goldens; exact text to me. No build until my word. No push.
