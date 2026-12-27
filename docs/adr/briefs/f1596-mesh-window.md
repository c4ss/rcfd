# Brief: F-1596, a window that shows a mesh and its making (lead, 2026-12-27)

Branch: mesh-window
Items: F-1596
ADR: 1681
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 153957

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> "how can I watch the mesh be built and the simulation run?" (the maintainer, as the lead quotes it)

- A scene whose source is a mesh of the project or the mesh of a case: the surface by patch, and a cut with whole cells and their edges, with the same camera controls.
- While a mesh is imported or made by a tool, the window follows its stages: surface, inside, layers, quality, with what is known so far; honest about stages that show no picture.
- When a run of that case starts, the same window goes on with the run; mesh edges are an option on results too.
- Claude opens it, the person can take over. By ADR 1599 no new tool: a value of an existing argument, few bytes, measured. No pages worked by hand.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-workspace/src/windows.rs 61596
- crates/rcfd-workspace/src/derive.rs 26387
- crates/rcfd-workspace/src/meshes.rs 43055
- apps/studio-web/src/renderer/scene/load.ts 6406
