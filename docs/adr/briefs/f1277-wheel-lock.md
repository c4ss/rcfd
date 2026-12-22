# Brief: F-1277 (lead, 2026-12-22)

Branch: f1277-wheel-lock
Items: F-1277
ADR: 1328
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 16039

The lead gave this work in a message; the agent filed the part on F-1277 here, word for word, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal Each listed text says what the ADRs say, with evidence, and a stale lock file of the Python wheel turns the script job red.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

F-1277 (new, ADR 1328): a script test that compares python/rcfd-py/Cargo.lock with the workspace: every dependency a workspace crate has in Cargo.toml is in the wheel's lock file. It fails on main d1659c0e4 (the missing miniz_oxide of rcfd-io) and passes on f1215-python-wheel-ci. Plain Python, a second at most, in the script
job; base your branch on f1215-python-wheel-ci. Write a proposal with the item's acceptance.
