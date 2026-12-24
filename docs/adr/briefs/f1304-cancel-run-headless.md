# Brief f1304-cancel-run-headless: a cancel ends a running run_headless at the next step

Branch: f1304-cancel-run-headless
Items: F-1304
ADR: 1434
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not stated; not stated; not stated; not stated; 53903

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1304 as it stands under Task.

## Reading list

- docs/adr/1370-f1281-registration-cancel-entry-points-in-the-engine.md 35443
- docs/adr/1416-f1305-registration-cancel-solid-run-until-its-first-write.md 18460

## Task

F-1304, ADR 1434, "Cancel a running run_headless".

Acceptance: A cancel of a running run_headless ends the run at the next step as stop_file does: the files already written stay and no answer is sent. An uncancelled run_headless gives the same answer and files as before, byte for byte.

At most 2 build jobs and 2 test threads, one cargo command at a time; no push.
