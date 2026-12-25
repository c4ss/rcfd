# Brief f1390-channel-les: the channel LES against the log law with the central convection in the matrix

Branch: f1390-channel-les
Items: F-1390
ADR: 1496
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 101242

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1390 as it stands under Task.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1471-f1380-registration-bdf2-with-central-convection.md 18342
- docs/adr/1183-f207-registration-inflow-outflow-channel-les.md 28877
- docs/adr/1184-f207-diagnosis-channel-les-step-time.md 23201
- crates/rcfd-turb/tests/f207_channel_les.rs 11466
- crates/rcfd-turb/tests/channel_les_growth_f1380.rs 5015

## Task

F-1390, ADR 1496: "Channel LES against the log law with the central convection in the matrix"; proposed in docs/roadmap/proposals/1471-F-1380.json, deps F-1380 and F-207.

Acceptance: Every limit not stated here is registered in the ADR before the run. The channel LES of ADR 1183 (H1), whose set-up stops as diverged at step 231 (ADR 1471), is run once with solver.central_implicit or its library option, everything else as registered in ADR 1183, against the limits of H1. The recorded text of ADR 1183 stays; its test is not edited, a new one carries the setting. The result says whether the log law is met and gives the largest Courant number and speed over the run.

The lead's additions: register it with everything as in ADR 1183 plus solver.central_implicit, then one hosted run on a gate branch of its own, split or checkpointed if it could pass the job's time limit, its expected duration said first. Read the notes of F-207 and of the items it names first. Brief and registration alone first, one thing switched at a time, defaults keep their bits, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked, two mutations per code change, proposal JSON, hand-back with tip and what is not proven. Local machine: 1 build job, 2 test threads. No push to main.
