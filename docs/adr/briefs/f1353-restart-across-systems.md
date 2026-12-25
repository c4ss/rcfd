# Brief f1353-restart-across-systems: a restart file goes from one system to the other

Branch: f1353-restart-across-systems
Items: F-1353
ADR: 1431
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not stated; not stated; not stated; not stated; 102363

Filed by the agent with the lead's words; the lead's message gave no size. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal A restart file written on Windows continues on Linux, and the other way round, where the meshes differ by rounding only; a mesh that differs by more is refused, and on one system every restart keeps its bits.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md 40949
- docs/roadmap/proposals/1418-F-1343.json 1459
- crates/rcfd-api/src/sim/restart.rs 45614

## Task

Item F-1353, the follow-up `restart-across-systems` of ADR 1418, with the acceptance of `docs/roadmap/proposals/1418-F-1343.json`:

Every limit not stated here is registered in the ADR before the run. A restart file written on Windows continues on Linux, and the other way round, where the two meshes have the same topology and their points differ by no more than a registered bound on rounding; the program says so in one message that names the largest difference. A mesh that differs by more is refused as today. On one system every restart keeps its bits. The two tests o2 of laminar_restart_f1317 pass on Linux unedited. At least two mutations.

Look first at how the check compares meshes and which bits differ. A same-system restart must stay bit-identical and a really different mesh must stay refused. New branch from `lead-batch20-1223` (a16e85d69 or later).

The registration is committed alone first, with the rounding bound. No edit of an existing test, golden or mutation patch. A hosted Linux run may be used for the crossing (`gate.yml`, `os=ubuntu-24.04`, `only=...`, on an own gate branch that is deleted afterwards); nothing else is pushed. At most 2 build jobs and 2 test threads, one cargo command at a time, own target folder.
