# Brief: F-1099 (lead, 2026-12-22)

Branch: f1099-refine-built-mesh
Items: F-1099
ADR: 1343
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 49098

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal For a case on a built mesh, refining, the coarse pre-solve and the cell estimate work from the recorded recipe as the acceptance says; what cannot be met is recorded with its cause.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1257-f1090-registration-landing-of-the-2d-block-families-on-main.md 25919
- crates/rcfd-api/src/refine.rs 7140

## Task (the lead's message)

- F-1099 (refine_case_mesh, the coarse pre-solve and the cell estimates of a built mesh from its recipe), ADR 1343, new worktree and branch f1099-refine-built-mesh off 744161af5 (batch 12; it contains the F-1090 work).
- Read the whole acceptance in docs/roadmap.json first, then crates/rcfd-api/src/refine.rs and the ADR of F-1090.
- Defaults and generator meshes keep their bits; new keys are optional and left out of hash and written text at the default.
- Existing tests and goldens are not edited: additive golden rows are allowed, anything else is listed for the maintainer.
- Register limits, negative controls and mutations before any run.
- Write registration, code and tests now, but do not compile until the lead sends word: the machine is full.
