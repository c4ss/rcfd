# Brief f1303-cancel-in-lag-estimate: a check of 1.5 million cells stops within 1 s of a cancel

Branch: f1303-cancel-in-lag-estimate
Items: F-1303
ADR: 1384
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not stated; not stated; not stated; not stated; 49669

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet it. First find by profile, not by guess, where the time between two looks at the token goes at 1.5 million cells, for the steady check and the pressure-lag estimate; list the places with their longest gap. If an estimate of 172 s is itself needlessly slow, say so and propose an item, do not mix it in.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1370-f1281-registration-cancel-entry-points-in-the-engine.md 33630

## Task

F-1303, deps F-1281, ADR 1384, branch and worktree f1303-cancel-in-lag-estimate on top of F-1281's tip.

Acceptance: A cancelled `run.check` of a transient case of 1.5 million cells stops within 1 s, wherever the cancel comes; `baseline_hashes` passes unedited. A steady `run.check` of 1.5 million cells stops within 1 s wherever the cancel comes.

Replies and results of an uncancelled check keep their bits; the cost of looking at the token below 1 %, measured. Order: brief, registration alone, code, runs. 2 jobs, 2 threads. A push run is near its mutation phase; when I say that its Studio phase has started, finish the running step and wait.
