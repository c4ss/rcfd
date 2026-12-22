# Brief: F-1285 (lead, 2026-12-22)

Branch: f1285-coarse-pipe-sweep
Items: F-1285
ADR: 1344
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 40169

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal The pipe clause that F-1099 has to leave open can be met by F-1285 once it runs.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md 14414
- crates/rcfd-api/src/init.rs 9716

## Task (the lead's message)

- F-1285: the coarse pre-solve (initial.method = coarse) for pipe_sweep, on the generator path and on a built pipe. ADR 1344, new branch and worktree f1285-coarse-pipe-sweep off d5a353564, registration first, then code and tests, not compiled.
- Propose title, deps (F-1099) and acceptance: the built pipe gives the generator path's bits, the pre-solve's counts divide as for the other families, every other case keeps its bits and texts.
- If an existing test asserts today's refusal of pipe_sweep, do not edit it: list file, line and the change needed, for the maintainer.
