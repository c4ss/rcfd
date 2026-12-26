# Brief: F-1429, whether the default 120 mm fan is independent of the mesh with 56 cells across the passage (lead, 2026-12-25)

Branch: f1429-fan-family-56
Items: F-1429
ADR: 1546
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): done; 0; 4; 0; 100888

Written down by the agent from the lead's message. The size line and the reading list are the agent's.

## Goal

/goal It is known whether the default 120 mm fan is independent of the mesh with 56 cells across the passage, by the acceptance of fan-family-around-56-across (it becomes F-1429), or each miss is recorded with its number.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1535-f1412-registration-what-the-default-fan-needs-across-the-passage.md 36888
- docs/adr/1423-f1344-registration-a-pressure-rise-of-the-computer-fan-independent-of-the-mesh.md 30672
- docs/fan-flow.md 18286

## Task, in the lead's words

> 1. The acceptance is the text in docs/roadmap/proposals/1535-F-1412.json. ADR 1546. New worktree and branch f1429-fan-family-56 from origin/f1412-fan-cells-across.
> 2. Try first, before any flow run, whether the generator builds the finest and the coarsest mesh. If it refuses the finest one, say so to me with the reason: then the second follow-up (offset-seam-folds-on-fine-meshes, it becomes F-1430) comes first, and you do that one in its own pull request.
> 3. Register limits, cell cap, run list and expected machine hours, commit, and start: you have my word for up to 40 machine hours, at most 2 jobs at a time (3 if the queue is empty). Above that, ask me first.
> 4. No default changes; a larger n_side as default is a question for the maintainer, with the list of tests it moves.
> 5. Rules as before (tests and runs only on hosted machines, no existing test, golden or planted fault edited, no trailers, draft pull request, docs/roadmap.json is mine).
> Report as last time, with the smallest mesh that is enough and its time, for somebody who designs a fan.
