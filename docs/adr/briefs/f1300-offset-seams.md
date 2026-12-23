# Brief: F-1300 (lead, 2026-12-22)

Branch: f1300-offset-seams
Items: F-1300
ADR: 1368
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Fan passage seams that match with an offset along the seam bring the two 120 mm fans to at most 70 degrees and skewness at most 4 behind an opt-in key.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below. The base acceptance is the follow-up at the end of ADR 1367.

## Task, in the lead's words

> Next, write only: F-1300 "Fan passage seams that match with an offset along the seam", deps F-1267 (and the periodic items it needs), phase as F-1267, ADR 1368, branch and worktree f1300-offset-seams off your F-1267 tip, with the acceptance of your follow-up, sharpened by me: behind an opt-in key, rom_reference() and ComputerFan::default() reach at most 70 degrees and skewness at most 4 on a mesh a case file can build; the seam pairs conserve (mass and momentum flux sums across the seam at round-off); a uniform flow and a solid-body swirl stay as exact as on the matching seam; default bits stay; smallest cell, wall distance, cell count and ratios as rows. State the lower bound of the angle as a function of the offset first and check the mesh against it.
>
> Do not trust "the solver should need no change": find by reading every place that assumes that seam nodes match one to one (generator, native mesh file, periodic pairing, wrap gradients, partition, sliding, inspect and check tools, export) and list each as safe, refused by name, or changed.
>
> Clean-room: open literature only. No edits of existing tests; exact text to me if needed. No build until my word. No push.
