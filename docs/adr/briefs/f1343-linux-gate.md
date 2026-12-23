# Brief f1343-linux-gate: a full gate on Linux, weekly and before a release

Branch: f1343-linux-gate
Items: F-1343
ADR: 1418
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not stated; not stated; not stated; not stated; 47763

Filed by the agent with the lead's words; the lead's message gave no size. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal A full gate on Linux runs weekly and before a release, with the known Windows-only records skipped by name; one hosted run shows it green or lists what fails with its cause.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1380-f1311-registration-the-integration-tests-on-linux.md 14336
- docs/investigations/f1311-linux-gate/skip-list.tsv 14245
- docs/adr/1141-the-linux-gates-failures-against-windows-records-scoping-record.md 5355

## Task

The maintainer has approved two things (the lead cites "the maintainer's answer of 2026-12-23, items 35 and 36"): (35) the Linux skip list `docs/investigations/f1311-linux-gate/skip-list.tsv` (129 rows: 122 recorded bit values that hold on Windows only, 7 defective tests) is put in force, read by a small option in `scripts/gate_test.py`; (36) a full gate on Linux runs weekly and before each release (a change of the workflows).

Item F-1343, "A full gate on Linux, weekly and before a release, with the known Windows-only records skipped by name". Base `lead-batch20-1223`. Every limit not stated here is registered in the ADR before the run.

- `gate_test.py` gets one option that reads the list; a listed test is reported as skipped with its reason, never as passed; a row that names no existing test fails the gate, so that the list cannot rot; without the option nothing changes. The option acts on Linux only, and says so.
- Tests that have been repaired or renamed since the list was made are taken off it, not kept: check each of the 129 rows against `lead-batch20-1223` by reading (F-1327 and F-1328 have changed Linux tests). The list may be shortened, not lengthened: a new row needs the maintainer.
- The workflow: a weekly schedule on `ubuntu-24.04` at an hour when the Windows gates do not run, split over shards so that no job comes near its time limit, and the same gate as a step that a release waits for. Look at how releases are made today and choose the smallest change. A red Linux gate is reported the way the Windows one is. The Windows gate and its inputs keep their behaviour.
- Planted faults: a listed test that does not exist, a listed test on Windows, an unlisted failing test; each is caught by a unit test of the scripts.
- One hosted Linux gate on a gate branch shows it green, or lists what fails with its cause. It starts only after 18:00 local time, with `gh workflow run gate.yml -R c4ss/rcfd --ref <branch> ...`; only that gate branch is pushed, and it is deleted at the end.
- `docs/process` says how to run it, what it costs and how a row leaves the list.

Order: brief, registration alone, code, tests, addendum, proposal. No edit of an existing test, golden, mutation patch or recorded value; new test files or new cases only. No push to main, no trailers, no local build of the Rust code.
