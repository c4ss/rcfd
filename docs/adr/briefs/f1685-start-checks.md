# Brief: F-1685 and F-1686, the check before a start and the message of a squeezed mesh (lead, 2026-12-31)

Branch: f1685-f1686-unit-and-moving-mesh
Items: F-1685, F-1686
ADR: 1769, 1770
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 16513

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

F-1685, from a complaint: `start_run` refuses a mesh without a unit although its own `set` states the scale. Every check before a start looks at the case as it will run, with its overrides; look for the same fault in `rcfd-runner start --set`, the check before the launch, the estimate and `check --set`. The unit is asked for early, by a hint in the answers of `import_mesh` and `new_case`, without a refusal and without a changed description of a tool.

F-1686, from a trial: a valve on a moving mesh ends with "residuals are not finite" and no word of the mesh. When a run on a moving mesh diverges and its worst cell is small, the message names cell, share, place, nearest moving wall and the way out; a warning comes once the share falls below a registered value. No default changes and no result moves.

One pull request for both, as a draft.

## Reading list

- docs/process/agent-rules.md 16513

## Task

As the goal says.
