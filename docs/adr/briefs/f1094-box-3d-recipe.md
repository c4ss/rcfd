# Brief: F-1094 (lead, 2026-12-22)

Branch: f1094-box-3d-recipe
Items: F-1094
ADR: 1361
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 282071

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: build_mesh takes box_3d with section = box, rectangles or triangles and records the layer stack (layers, axis, piston patch) as a provided structure, and dynamic_mesh.deformation = layering accepts a built box through that record. Equality with the generator bit for bit, as in F-1090 and F-1096, and the refusal of a layering case whose file does not hold the record, by name. A record that does not fit the mesh in its file (planted wrong axis, wrong layer count, wrong patch) must be refused, not believed.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md 38780
- docs/adr/1257-f1090-registration-landing-of-the-2d-block-families-on-main.md 25919
- docs/adr/1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md 23902
- crates/rcfd-api/src/dynmesh.rs 82709
- crates/rcfd-api/src/built.rs 3811
- crates/rcfd-io/src/native_mesh.rs 35126
- crates/rcfd-workspace/src/build.rs 24445
- crates/rcfd-mesh/src/layering.rs 31340

## Task (the lead's message)

- Next: F-1094 "Build recipe of box_3d with its sections, and layering accepted on a built box by its recorded layer stack", ADR 1361, branch and worktree f1094-box-3d-recipe off a7917533a with be2bcb4f1 (batch 13) merged (--no-ff).
- F-259 is partial: use what is there and name what you leave out. Additive golden rows are pre-approved; any other edit of an existing test comes to me as exact text (inspect_mesh_families_f1158.rs builds each family: name the edit).
- Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. Write only until my build word. One target folder per source tree. No push.
