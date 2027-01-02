# Brief: F-1839, start patches that a gas ignores (lead, 2027-01-02)

Branch: f1839-start-patches-of-a-gas
Items: F-1839
ADR: 1895
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 113769

The lead gave this work as a message; the agent filed it here. The reading list and its sum are the agent's.

## Goal

/goal F-1839: with a gas of variable density `initial.patches` are not ignored without a word. Prove it for each field, warn with SV338, prepare the change that honours them without merging it, and let the warning of a runaway from rest say what to do.

## Reading list

- crates/rcfd-api/src/registers.rs 24839
- crates/rcfd-api/src/vd.rs 29071
- crates/rcfd-api/src/value_range.rs 7376
- crates/rcfd-api/src/rules.rs 52483

Together 113769 bytes; about 40000 of them were read, in parts.

## Task

1. Prove which fields are ignored, `k` and `omega` included.
2. Warn now, rule SV338, naming patch and field. No result changes.
3. Honouring the patches waits for the maintainer: a ready patch with tests, and a list of every case and test that it would change.
4. The warning of a start at rest that runs away at the first step names the cause, if it is certain from the numbers.
