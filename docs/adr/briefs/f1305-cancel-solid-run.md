# Brief f1305-cancel-solid-run: a cancel ends solid_run until its first write

Branch: f1305-cancel-solid-run
Items: F-1305
ADR: 1416
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not stated; not stated; not stated; not stated; 75667

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1305 as it stands under Task.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1370-f1281-registration-cancel-entry-points-in-the-engine.md 35443
- docs/adr/1384-f1303-registration-cancel-inside-the-pressure-lag-estimate.md 24185

## Task

F-1305, ADR 1416, "Cancel solid_run until its first write", on a new branch f1305-cancel-solid-run off the F-1303 tip.

Acceptance: Every limit not stated here is registered in the ADR before the run. A cancel of solid_run before its first write leaves the folder byte for byte as before and stops within a time registered in the ADR before the run, a single matrix factorisation excepted and named. An uncancelled solid_run gives the same answer and files as before.

Brief and registration alone before code; at least two mutations; no edit of an existing test, golden, mutation patch or recorded value; 2 jobs, 2 threads; no push. F-1304 after it.
