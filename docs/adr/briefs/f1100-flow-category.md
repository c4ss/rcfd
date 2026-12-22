# Brief: F-1100 (lead, 2026-12-22)

Branch: f1100-flow-category
Items: F-1100
ADR: 1366
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 283000

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is about the sum of the reading list.

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: the category follows from the regions and the recipe that the mesh file provides, with the reason naming the region; every case that has a category today keeps it, shown on all shipped cases before and after;
a case that merely looks like a rotor (a zone named rotor without a rotational pair, a pair without a zone) is a negative control.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0817-f977-registration-layouts-chosen-by-the-case-category.md 35665
- docs/adr/1253-f1096-registration-axial-fan-passage-recipe-landed-on-main.md 30501
- crates/rcfd-workspace/src/view.rs 197718
- crates/rcfd-api/src/periodic_pairs.rs 16289

## Task (the lead's message)

Next, write only: F-1100 "The canvas's flow category from the mesh's regions and recipe instead of mesh.generator = axial_fan_sector", ADR 1366, branch and worktree f1100-flow-category off lead-batch14-1222 (6cd356cb3).

Order: brief filed with my words, registration alone before code, then code, tests, mutation patches. No edits of existing tests; exact text to me if needed. No build until my word. No push.
