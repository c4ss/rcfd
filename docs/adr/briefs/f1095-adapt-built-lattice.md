# Brief: F-1095 (lead, 2026-12-22)

Branch: f1095-adapt-built-lattice
Items: F-1095
ADR: 1364
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 184063

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it. The same rule as in F-1094: the lattice is rebuilt from the recipe and compared, never believed; a record that does not fit is refused by name; a file without it is refused by name; equality with the generator path bit for bit, over at least two adaptation events. Say what happens to the recorded lattice and layer stack after an adaptation or a layering event is written out.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md 38780
- docs/adr/0262-f342-registration-case-key-for-the-adaptive-steady-loop.md 45747
- docs/adr/1361-f1094-registration-build-recipe-of-box-3d-and-layering-on-a-built-box.md 23029
- crates/rcfd-api/src/sim/adapt.rs 29881
- crates/rcfd-workspace/src/build.rs 26003
- crates/rcfd-api/src/layer_record.rs 4584

## Task (the lead's message)

- Next: F-1095 "[mesh.adapt] on a built cavity_2d, box_2d or box_3d mesh by its recorded lattice", ADR 1364, branch and worktree f1095-adapt-built-lattice off d05b59a84.
- Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. No edits of existing tests; exact text to me if one is needed (f1158 perhaps again: then make it one edit together with yours). Write only until my build word; keep to 2 jobs in every shell, scratch copies included. No push.
