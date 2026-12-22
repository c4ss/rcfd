# Brief: F-1267 (lead, 2026-12-22)

Branch: f1267-c-grid-angle
Items: F-1267
ADR: 1367
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The shipped cases/axial_fan_cgrid and the c_grid passage with every other key at its default come to at most 70 degrees and skewness at most 4 behind an opt-in key.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json` (on main; this branch's copy does not hold it yet).

## Task, in the lead's words

> Next, write only: F-1267 "Quality of the axial fan C-grid mesh: non-orthogonality 79.7 degrees against the limit of 70", ADR 1367, branch and worktree f1267-c-grid-angle off your F-1266 tip.
>
> /goal Read the item's full acceptance in docs/roadmap.json and meet it: the shipped cases/axial_fan_cgrid and the c_grid passage with every other key at its default, at most 70 degrees and skewness at most 4 behind an opt-in key. Work as you did for F-1266: a model of the generator first, checked against rcfd check-mesh, then where and why, then the remedy, with the rejected ones named. Beyond the acceptance, as rows without a limit: the 120 mm fan of docs/fan-project-breakdown.md with its 40 to 78 degrees of stagger, since that mesh is the project's goal; if 70 degrees cannot be reached there by this route, say what the lower bound is and why, and word the follow-up that would.
>
> Smallest cell, wall distance, cell count and cell ratios as rows, as before. Clean-room: open literature only. Default bits stay. No edits of existing tests; exact text to me if needed. No build until my word. No push.
