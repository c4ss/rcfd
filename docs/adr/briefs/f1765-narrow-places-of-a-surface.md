# Brief: F-1765, narrow places of a surface before it is meshed (lead, 2027-01-01)

Branch: narrow-strips
Items: F-1765
ADR: 1821
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): done; 0; 0; 0; 140113

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/shape-report.md 4022
- crates/rcfd-cli/src/cmd_shape.rs 8589
- crates/rcfd-workspace/src/build/surface.rs 17576
- docs/adr/1675-f1571-registration-a-report-of-the-shape-of-a-closed-surface.md 12516
- crates/rcfd-mesh/src/surface.rs 30509
- crates/rcfd-workspace/src/inventory.rs 50388

## Task (the lead's message, shortened)

> Before meshing, search a surface (STL, or the groups of a mesh) for strips, ledges and edges much narrower than the cell size asked for; name each with place, width and group. Put it where check-mesh or inspect_mesh already reports on surfaces, no new tool. Judge it on general shapes: a step with a 0.05 ledge, a clean fillet that must not be named, a thin plate whose thickness is meant. Register first, as usual.

## Goal

The task, as ADR 1821 states it.
