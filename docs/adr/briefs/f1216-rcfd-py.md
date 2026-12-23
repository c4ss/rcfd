# Brief: F-1216 (lead, 2026-12-23)

Branch: f1216-rcfd-py
Items: F-1216
ADR: 1378
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 135150

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal Meet it with the smallest binding: the mirror is made from the schema, not written by hand, so that a new key needs no edit; say how a key that is no Python name is reached. Every limit registered, a test that a schema key missing from the mirror fails.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1171-f083-registration-a-pyo3-wheel-and-the-cavity-in-process.md 29882
- docs/adr/1324-f1215-registration-ci-job-for-the-python-wheel.md 12685
- docs/python.md 5725
- python/rcfd-py/src/lib.rs 4165
- crates/rcfd-core/src/settings.rs 49443
- crates/rcfd-post/src/monitors.rs 17211

## Task (the lead's message)

Next, write only: F-1216, rcfd_py beyond run (check, reports and monitors, typed mirror of the settings), ADR 1378, branch and worktree f1216-rcfd-py off lead-batch16-1223. Read its acceptance in docs/roadmap.json.

The wheel is built by python-wheel.yml hosted; prefer that for the proof. No global installs here: a virtual environment in your scratch folder. Order: brief with my words, registration alone, code, tests with negative controls, mutation patch. No build until my word. No push.
